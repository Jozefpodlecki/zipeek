use crate::{difficulty, visual};
use std::mem;
use std::{collections::BTreeMap, fs, io::ErrorKind, path::Path};

use zipeek_data_protocol::*;

use crate::{error::*, jsonl::*, sources::*};

pub const BATCH_SIZE: usize = 10_000;

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct ClassificationAudit {
    pub categorized_entries: usize,
    pub reviewed_uncategorized_entries: usize,
    pub senses: usize,
    pub categorized_senses: usize,
    pub senses_with_pos: usize,
    pub category_frequencies: BTreeMap<CategoryId, usize>,
}

pub(crate) fn classification_audit(dictionary: &Dictionary) -> ClassificationAudit {
    let mut audit = ClassificationAudit::default();
    for entry in &dictionary.entries {
        let categorized = entry
            .senses
            .iter()
            .any(|sense| !sense.category_ids.is_empty());
        audit.categorized_entries += usize::from(categorized);
        audit.reviewed_uncategorized_entries +=
            usize::from(!categorized && entry.review_status == ReviewStatus::Reviewed);
        for sense in &entry.senses {
            audit.senses += 1;
            audit.categorized_senses += usize::from(!sense.category_ids.is_empty());
            audit.senses_with_pos += usize::from(!sense.parts_of_speech.is_empty());
            for id in &sense.category_ids {
                *audit.category_frequencies.entry(*id).or_default() += 1;
            }
        }
    }
    audit
}

fn coverage_percentage(classified: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    classified as f64 * 100.0 / total as f64
}

pub(crate) fn load(directory: &Path, source_root: Option<&Path>) -> Result<Dictionary> {
    let mut dictionary: Dictionary = read_json(&directory.join("metadata.json"))?;
    if !dictionary.entries.is_empty()
        || !dictionary.omissions.is_empty()
        || !dictionary.example_sentences.is_empty()
        || !dictionary.entry_example_sentences.is_empty()
        || dictionary.difficulty.is_some()
        || dictionary.visual.is_some()
    {
        return Err(CompilerError::MetadataContainsRecords);
    }
    for path in numbered_batches(directory)? {
        let mut entries = read_records::<LexicalEntry>(&path)?;
        if entries.is_empty() {
            return Err(CompilerError::EmptyBatch { path });
        }
        if entries.len() > BATCH_SIZE {
            return Err(CompilerError::BatchTooLarge {
                path,
                limit: BATCH_SIZE,
            });
        }
        dictionary.entries.append(&mut entries);
    }
    let omissions = directory.join("omissions.jsonl");
    match fs::symlink_metadata(&omissions) {
        Ok(metadata) if metadata.is_file() => {
            dictionary.omissions = read_records::<SourceOmission>(&omissions)?
        }
        Ok(_) => return Err(CompilerError::BatchName { path: omissions }),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(io_error(&omissions, error)),
    }
    let sentences = directory.join("example_sentences.jsonl");
    if sentences
        .try_exists()
        .map_err(|error| io_error(&sentences, error))?
    {
        dictionary.example_sentences = read_records::<ExampleSentence>(&sentences)?;
    }
    let associations = directory.join("entry_example_sentences.jsonl");
    if associations
        .try_exists()
        .map_err(|error| io_error(&associations, error))?
    {
        dictionary.entry_example_sentences = read_records::<EntryExampleSentence>(&associations)?;
    }
    let difficulty = directory.join("difficulty");
    if difficulty
        .try_exists()
        .map_err(|error| io_error(&difficulty, error))?
    {
        dictionary.difficulty = Some(difficulty::read_dataset(&difficulty)?);
    }
    let visual_directory = directory.join("visual");
    if visual_directory.try_exists().map_err(|error| io_error(&visual_directory, error))? {
        dictionary.visual = Some(visual::read_dataset(&visual_directory)?);
    }
    check_inventory(&dictionary)?;
    validate_dictionary(&dictionary)?;
    visual::verify(&dictionary)?;
    dictionary.canonicalize();
    if let Some(root) = source_root {
        verify_sources(root, &dictionary)?;
    }
    Ok(dictionary)
}

pub(crate) fn print_audit(dictionary: &Dictionary) -> Result<()> {
    let audit = audit_coverage(dictionary)?;
    visual::print_audit(dictionary);
    println!(
        "Example sentences: {}; associations: {}; pending sentences: {}; entries without reviewed examples: {}",
        audit.sentences,
        audit.example_associations,
        audit.pending_sentences,
        audit.entries_without_examples
    );
    if let Some(difficulty) = &dictionary.difficulty {
        println!(
            "Difficulty methodology v{}: {} assessments ({} pending)",
            difficulty.framework.version,
            difficulty.assessments.len(),
            audit.pending_difficulty_assessments
        );
    }
    println!(
        "Sentence high-water: {}; next ID: {:?}",
        dictionary.sentence_id_high_water,
        dictionary.sentence_id_high_water.checked_add(1)
    );
    println!(
        "Entries: {} ({} pending)",
        dictionary.entries.len(),
        audit.pending_entries
    );
    println!(
        "Reviewed entries: {}",
        dictionary.entries.len() - audit.pending_entries
    );
    let classification = classification_audit(dictionary);
    println!(
        "Categorized entries: {}; uncategorized entries: {}; reviewed uncategorized entries: {}",
        classification.categorized_entries,
        dictionary.entries.len() - classification.categorized_entries,
        classification.reviewed_uncategorized_entries,
    );
    println!(
        "Senses: {}; categorized: {}; uncategorized: {}; category coverage: {:.2}%",
        classification.senses,
        classification.categorized_senses,
        classification.senses - classification.categorized_senses,
        coverage_percentage(classification.categorized_senses, classification.senses),
    );
    println!(
        "Senses with POS: {}; without POS: {}; POS coverage: {:.2}%",
        classification.senses_with_pos,
        classification.senses - classification.senses_with_pos,
        coverage_percentage(classification.senses_with_pos, classification.senses),
    );
    let active_categories = dictionary
        .categories
        .iter()
        .filter(|category| !category.retired)
        .count();
    println!(
        "Distinct categories used: {}; active categories unused: {}",
        classification.category_frequencies.len(),
        active_categories - classification.category_frequencies.len(),
    );
    let frequencies = classification
        .category_frequencies
        .iter()
        .map(|(id, count)| format!("{}: {count}", id.get()))
        .collect::<Vec<_>>()
        .join(", ");
    println!("Category sense frequencies (ID: count): {frequencies}");
    let diagnostics = audit_category_assignments(dictionary)?;
    let uncategorized = diagnostics.iter().filter(|item| item.kind == CategoryAssignmentDiagnosticKind::Uncategorized).count();
    println!("Category assignment review: {uncategorized} uncategorized senses; {} ancestor/descendant co-assignments", diagnostics.len() - uncategorized);
    for item in diagnostics.iter().take(20) {
        let sources = item.source_records.iter()
            .map(|(snapshot, record)| format!("{}:{}", snapshot.get(), record.get()))
            .collect::<Vec<_>>().join(", ");
        println!("Category review entry={} sense={} reviewed_entry={} diagnostic={:?} source_records=[{sources}]", item.entry_id.get(), item.sense_id.get(), item.reviewed_entry, item.kind);
    }
    if diagnostics.len() > 20 {
        println!("Showing the first 20 of {} deterministic review findings; inspect canonical entry records for full evidence", diagnostics.len());
    }
    println!("Uncategorized senses and ancestor co-assignments require evidence review; neither is automatically a missing or redundant assignment.");
    println!(
        "Invalid category references: 0; duplicate category references: 0; invalid POS references: 0 (structural validation prerequisite)"
    );
    println!(
        "Classification limitation: empty categories do not distinguish justified absence, unresolved classification and unreviewed senses; coverage is not editorial quality."
    );
    println!(
        "Entry high-water: {}; next ID: {:?}",
        dictionary.entry_id_high_water,
        dictionary.entry_id_high_water.checked_add(1)
    );
    println!(
        "Sense high-water: {}; next ID: {:?}",
        dictionary.sense_id_high_water,
        dictionary.sense_id_high_water.checked_add(1)
    );
    for source in &audit.sources {
        let snapshot = dictionary
            .source_snapshots
            .iter()
            .find(|snapshot| snapshot.id == source.snapshot_id)
            .ok_or(ValidationError::UnknownSource(source.snapshot_id))?;
        println!(
            "Source {} ({}): {} total; {} reviewed; {} pending; {} omitted; {} remaining; licence {:?}",
            source.snapshot_id.get(),
            snapshot.filename,
            source.record_count,
            source.reviewed,
            source.pending,
            source.omitted,
            source.remaining,
            source.license_status,
        );
        if let Some(record) = source.first_unaccounted_record_id {
            println!("  First unaccounted record: {}", record.get());
        }
        if let Some(record) = source.first_pending_record_id {
            println!("  First pending record: {}", record.get());
        }
    }
    println!(
        "Complete: {}; publishable by structural gate: {}",
        audit.is_complete(),
        audit.is_publishable()
    );
    Ok(())
}

pub(crate) fn compile(mut dictionary: Dictionary, output: &Path, wip: bool) -> Result<()> {
    if dictionary.entries.is_empty() && !wip {
        return Err(CompilerError::EmptyDictionary);
    }
    if !wip && !audit_coverage(&dictionary)?.is_publishable() {
        return Err(CompilerError::PublicationBlocked);
    }
    visual::verify(&dictionary)?;
    if !wip {
        if let Some(visual) = &mut dictionary.visual {
            let before = visual.assessments.len();
            visual.retain_reviewed();
            println!("Excluded {} visual assessments without reviewed publishable data", before - visual.assessments.len());
        }
    }
    let encoded = encode_dictionary(dictionary)?;
    match fs::read(output) {
        Ok(existing) if existing == encoded => {
            println!("{} bytes reused from {}", encoded.len(), output.display());
            return Ok(());
        }
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(io_error(output, error)),
    }
    decode_dictionary(&encoded)?;
    replace_binary(output, &encoded)?;
    println!("{} bytes written to {}", encoded.len(), output.display());
    Ok(())
}

pub(crate) fn read_binary(path: &Path) -> Result<Dictionary> {
    let bytes = fs::read(path).map_err(|source| io_error(path, source))?;
    let dictionary = decode_dictionary(&bytes)?;
    visual::verify(&dictionary)?;
    check_inventory(&dictionary)?;
    Ok(dictionary)
}

pub(crate) fn export(dictionary: Dictionary, directory: &Path) -> Result<()> {
    fs::create_dir(directory).map_err(|source| io_error(directory, source))?;
    write_export(dictionary, directory)
}

pub fn write_export(mut dictionary: Dictionary, directory: &Path) -> Result<()> {
    visual::verify(&dictionary)?;
    dictionary.canonicalize();
    let entries = mem::take(&mut dictionary.entries);
    let omissions = mem::take(&mut dictionary.omissions);
    let sentences = mem::take(&mut dictionary.example_sentences);
    let associations = mem::take(&mut dictionary.entry_example_sentences);
    let difficulty = dictionary.difficulty.take();
    let visual = dictionary.visual.take();
    write_json(&directory.join("metadata.json"), &dictionary)?;
    for (index, batch) in entries.chunks(BATCH_SIZE).enumerate() {
        let path = directory.join(format!("{:03}.jsonl", index + 1));
        write_records(&path, batch)?;
    }
    if !omissions.is_empty() {
        write_records(&directory.join("omissions.jsonl"), &omissions)?;
    }
    if !sentences.is_empty() {
        write_records(&directory.join("example_sentences.jsonl"), &sentences)?;
    }
    if !associations.is_empty() {
        write_records(
            &directory.join("entry_example_sentences.jsonl"),
            &associations,
        )?;
    }
    if let Some(difficulty) = difficulty {
        difficulty::write_dataset(&directory.join("difficulty"), &difficulty)?;
    }
    if let Some(visual) = visual {
        visual::write_dataset(&directory.join("visual"), &visual)?;
    }
    println!(
        "Exported {} entries to {}",
        entries.len(),
        directory.display()
    );
    Ok(())
}
