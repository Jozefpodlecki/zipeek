use super::{
    candidate::CandidateDirectory,
    manifest::{MANIFEST, ValidatedBundle, checked_file, validate},
};
use crate::{error::Result, integrity::hash_file};
use flate2::write::GzEncoder;
use std::{fs, io::copy as io_copy, path::Path};

pub fn compress_latest(root: &Path) -> Result<()> {
    let candidate = CandidateDirectory::latest(root)?;
    compress_candidate(root, candidate.path())
}

fn compress_candidate(root: &Path, candidate: &Path) -> Result<()> {
    let ValidatedBundle {
        report: mut manifest,
        database,
        ..
    } = validate(root, candidate, false)?;
    let source = checked_file(candidate, &database)?;
    let compressed_name = format!("{database}.gz");
    let compressed = candidate.join(&compressed_name);
    if compressed.exists() && fs::symlink_metadata(&compressed)?.file_type().is_symlink() {
        return Err("Compressed dictionary output must not be a symlink".into());
    }
    let temporary = candidate.join(format!("{compressed_name}.part"));
    let manifest_path = candidate.join(MANIFEST);
    let temporary_manifest = candidate.join(format!("{MANIFEST}.part"));
    if temporary.exists() || temporary_manifest.exists() {
        return Err(
            "Previous compression temporary file exists; resolve it before retrying".into(),
        );
    }
    let result = (|| -> Result<()> {
        let mut reader = fs::File::open(&source)?;
        let writer = fs::File::create(&temporary)?;
        let mut encoder = GzEncoder::new(writer, flate2::Compression::best());
        io_copy(&mut reader, &mut encoder)?;
        encoder.finish()?.sync_all()?;
        let (size, sha256) = hash_file(&temporary)?;
        let files = manifest["files"]
            .as_array_mut()
            .ok_or("Missing artifact entries")?;
        files.retain(|entry| entry["path"].as_str() != Some(compressed_name.as_str()));
        files.push(serde_json::json!({
            "path": compressed_name,
            "size_bytes": size,
            "sha256": sha256
        }));
        fs::write(
            &temporary_manifest,
            format!("{}\n", serde_json::to_string_pretty(&manifest)?),
        )?;
        fs::rename(&temporary, &compressed)?;
        fs::rename(&temporary_manifest, &manifest_path)?;
        validate(root, candidate, false)?;
        println!(
            "Compressed dictionary: {} ({:.2} MiB, {} bytes)",
            compressed.display(),
            size as f64 / (1024.0 * 1024.0),
            size
        );
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
        let _ = fs::remove_file(&temporary_manifest);
    }
    result
}
