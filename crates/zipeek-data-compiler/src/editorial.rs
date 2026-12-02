use std::{fs, io::Write, path::Path};

use zipeek_data_protocol::{
    Dictionary, LexicalEntry, SourceOmission, audit_coverage, decode_dictionary, encode_dictionary,
    validate_dictionary, ValidationError,
};

use crate::{
    error::{CompilerError, Result},
    jsonl::{io_error, numbered_batches, read_json, read_records, write_json, write_new, write_records},
    sources::{check_inventory, verify_sources},
};

const BATCH_SIZE: usize = 1_000;

pub(crate) fn load(directory: &Path, source_root: Option<&Path>) -> Result<Dictionary> {
    let mut dictionary: Dictionary = read_json(&directory.join("metadata.json"))?;
    if !dictionary.entries.is_empty() || !dictionary.omissions.is_empty() {
        return Err(CompilerError::MetadataContainsRecords);
    }
    for path in numbered_batches(directory)? {
        let mut entries = read_records::<LexicalEntry>(&path)?;
        if entries.is_empty() {
            return Err(CompilerError::EmptyBatch { path });
        }
        if entries.len() > BATCH_SIZE {
            return Err(CompilerError::BatchTooLarge { path, limit: BATCH_SIZE });
        }
        dictionary.entries.append(&mut entries);
    }
    let omissions = directory.join("omissions.jsonl");
    match fs::symlink_metadata(&omissions) {
        Ok(metadata) if metadata.is_file() => dictionary.omissions = read_records::<SourceOmission>(&omissions)?,
        Ok(_) => return Err(CompilerError::BatchName { path: omissions }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(io_error(&omissions, error)),
    }
    check_inventory(&dictionary)?;
    validate_dictionary(&dictionary)?;
    dictionary.canonicalize();
    if let Some(root) = source_root {
        verify_sources(root, &dictionary)?;
    }
    Ok(dictionary)
}

pub(crate) fn print_audit(dictionary: &Dictionary) -> Result<()> {
    let audit = audit_coverage(dictionary)?;
    println!("Entries: {} ({} pending)", dictionary.entries.len(), audit.pending_entries);
    println!("Entry high-water: {}; next ID: {:?}", dictionary.entry_id_high_water, dictionary.entry_id_high_water.checked_add(1));
    println!("Sense high-water: {}; next ID: {:?}", dictionary.sense_id_high_water, dictionary.sense_id_high_water.checked_add(1));
    for source in &audit.sources {
        let snapshot = dictionary.source_snapshots.iter().find(|snapshot| snapshot.id == source.snapshot_id)
            .ok_or(ValidationError::UnknownSource(source.snapshot_id))?;
        println!(
            "Source {} ({}): {} total; {} reviewed; {} pending; {} omitted; {} remaining; licence {:?}",
            source.snapshot_id.get(), snapshot.filename, source.record_count, source.reviewed, source.pending,
            source.omitted, source.remaining, source.license_status,
        );
        if let Some(record) = source.first_unaccounted_record_id {
            println!("  First unaccounted record: {}", record.get());
        }
        if let Some(record) = source.first_pending_record_id {
            println!("  First pending record: {}", record.get());
        }
    }
    println!("Complete: {}; publishable by structural gate: {}", audit.is_complete(), audit.is_publishable());
    Ok(())
}

pub(crate) fn compile(dictionary: Dictionary, output: &Path, wip: bool) -> Result<()> {
    if dictionary.entries.is_empty() {
        return Err(CompilerError::EmptyDictionary);
    }
    if !wip && !audit_coverage(&dictionary)?.is_publishable() {
        return Err(CompilerError::PublicationBlocked);
    }
    let encoded = encode_dictionary(dictionary)?;
    write_new(output, |writer| {
        writer.write_all(&encoded).map_err(|source| io_error(output, source))
    })?;
    println!("{} bytes written to {}", encoded.len(), output.display());
    Ok(())
}

pub(crate) fn read_binary(path: &Path) -> Result<Dictionary> {
    let bytes = fs::read(path).map_err(|source| io_error(path, source))?;
    let dictionary = decode_dictionary(&bytes)?;
    check_inventory(&dictionary)?;
    Ok(dictionary)
}

pub(crate) fn export(mut dictionary: Dictionary, directory: &Path) -> Result<()> {
    fs::create_dir(directory).map_err(|source| io_error(directory, source))?;
    dictionary.canonicalize();
    let entries = std::mem::take(&mut dictionary.entries);
    let omissions = std::mem::take(&mut dictionary.omissions);
    write_json(&directory.join("metadata.json"), &dictionary)?;
    for (index, batch) in entries.chunks(BATCH_SIZE).enumerate() {
        let path = directory.join(format!("{:03}.jsonl", index + 1));
        write_records(&path, batch)?;
    }
    if !omissions.is_empty() {
        write_records(&directory.join("omissions.jsonl"), &omissions)?;
    }
    println!("Exported {} entries to {}", entries.len(), directory.display());
    Ok(())
}
