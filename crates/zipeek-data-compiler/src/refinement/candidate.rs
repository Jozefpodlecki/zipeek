use std::{fs, io::Write, path::Path};

use serde::Serialize;
use serde_json::{Value, json};
use zipeek_data_protocol::LexicalEntry;

use crate::{
    error::Result,
    jsonl::{
        io_error, json_error, numbered_batches, read_records, write_json, write_new, write_records,
    },
    lookup::SourceIndex,
};

use super::proposal::{Prepared, invalid, prepare};

/// Append-only candidate export. It deliberately does not replace the active editorial
/// directory: explicit integration and review remain the editor's responsibility.
/// Existing JSONL bytes are preserved even when the final batch receives new records.
pub fn accept(
    path: &Path,
    index: &SourceIndex,
    directory: &Path,
    source_root: &Path,
    output: &Path,
    reviewed_digest: &str,
) -> Result<Value> {
    let prepared = prepare(path, index)?;
    accept_prepared(
        index,
        directory,
        source_root,
        output,
        &prepared,
        reviewed_digest,
    )
}

pub(super) fn accept_prepared(
    index: &SourceIndex,
    directory: &Path,
    source_root: &Path,
    output: &Path,
    prepared: &Prepared,
    reviewed_digest: &str,
) -> Result<Value> {
    if prepared.pending_enrichment != 0 {
        return Err(super::CorpusError::PendingEnrichment {
            entries: prepared.pending_enrichment,
        }
        .into());
    }
    if prepared.proposal_sha256 != reviewed_digest {
        return Err(invalid(
            "explicit review digest must match the exact proposal bytes",
        ));
    }
    index.ensure_current(directory, source_root)?;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = parent
        .canonicalize()
        .map_err(|error| io_error(parent, error))?;
    let source = directory
        .canonicalize()
        .map_err(|error| io_error(directory, error))?;
    let raw = source_root
        .canonicalize()
        .map_err(|error| io_error(source_root, error))?;
    if parent.starts_with(&source) || parent.starts_with(&raw) {
        return Err(invalid(
            "candidate output must be outside the active editorial directory",
        ));
    }
    // create_dir rejects existing destinations; an error cannot overwrite user files.
    fs::create_dir(output).map_err(|error| io_error(output, error))?;
    let result = write_candidate(directory, output, index, prepared).and_then(|()| {
        index.ensure_current(directory, source_root)?;
        let written = crate::editorial::load(output, None)?;
        if written != prepared.dictionary {
            return Err(invalid(
                "detached candidate does not round-trip to the prepared dictionary",
            ));
        }
        Ok(())
    });
    if let Err(error) = result {
        // Only this newly created directory is owned by this operation.
        let _ = fs::remove_dir_all(output);
        return Err(error);
    }
    Ok(
        json!({"status":"candidate_exported_pending_review","output":output,"proposal_sha256":prepared.proposal_sha256,"new_entries":prepared.summary["new_entries"],"new_sentences":prepared.summary["new_sentences"],"pending_difficulty_assessments":prepared.assessments.len(),"active_canonical_written":false}),
    )
}

fn append_records<T: Serialize>(path: &Path, original: Option<&Path>, records: &[T]) -> Result<()> {
    write_new(path, |writer| {
        if let Some(original) = original {
            let bytes = fs::read(original).map_err(|error| io_error(original, error))?;
            writer
                .write_all(&bytes)
                .map_err(|error| io_error(path, error))?;
            if !records.is_empty() && !bytes.is_empty() && !bytes.ends_with(b"\n") {
                writer
                    .write_all(b"\n")
                    .map_err(|error| io_error(path, error))?;
            }
        }
        for record in records {
            serde_json::to_writer(&mut *writer, record).map_err(|error| json_error(path, error))?;
            writer
                .write_all(b"\n")
                .map_err(|error| io_error(path, error))?;
        }
        Ok(())
    })
}

fn existing(path: &Path) -> Result<Option<&Path>> {
    Ok(path
        .try_exists()
        .map_err(|error| io_error(path, error))?
        .then_some(path))
}

fn write_candidate(
    directory: &Path,
    output: &Path,
    index: &SourceIndex,
    prepared: &Prepared,
) -> Result<()> {
    let mut metadata = prepared.dictionary.clone();
    let new_entries = metadata.entries.split_off(index.dictionary.entries.len());
    let new_sentences = metadata
        .example_sentences
        .split_off(index.dictionary.example_sentences.len());
    // Links are sorted by entry ID; every proposal is a newly allocated entry.
    let new_links = metadata
        .entry_example_sentences
        .split_off(index.dictionary.entry_example_sentences.len());
    metadata.entries.clear();
    metadata.example_sentences.clear();
    metadata.entry_example_sentences.clear();
    metadata.omissions.clear();
    metadata.difficulty = None;
    write_json(&output.join("metadata.json"), &metadata)?;
    let batches = numbered_batches(directory)?;
    let mut remaining = new_entries.as_slice();
    for (i, batch) in batches.iter().enumerate() {
        let name = batch
            .file_name()
            .ok_or_else(|| invalid("invalid batch filename"))?;
        let take = if i + 1 == batches.len() {
            let count = read_records::<LexicalEntry>(batch)?.len();
            remaining.len().min(
                crate::editorial::BATCH_SIZE
                    .checked_sub(count)
                    .ok_or_else(|| invalid("batch exceeds capacity"))?,
            )
        } else {
            0
        };
        append_records(&output.join(name), Some(batch), &remaining[..take])?;
        remaining = &remaining[take..];
    }
    for (i, entries) in remaining.chunks(crate::editorial::BATCH_SIZE).enumerate() {
        write_records(
            &output.join(format!("{:03}.jsonl", batches.len() + i + 1)),
            entries,
        )?;
    }
    let omissions = directory.join("omissions.jsonl");
    if let Some(original) = existing(&omissions)? {
        fs::copy(original, output.join("omissions.jsonl"))
            .map_err(|error| io_error(original, error))?;
    }
    for (name, has_new) in [
        ("example_sentences.jsonl", !new_sentences.is_empty()),
        ("entry_example_sentences.jsonl", !new_links.is_empty()),
    ] {
        let original = directory.join(name);
        let original = existing(&original)?;
        if original.is_none() && !has_new {
            continue;
        }
        if name == "example_sentences.jsonl" {
            append_records(&output.join(name), original, &new_sentences)?;
        } else {
            append_records(&output.join(name), original, &new_links)?;
        }
    }
    let difficulty = output.join("difficulty");
    fs::create_dir(&difficulty).map_err(|error| io_error(&difficulty, error))?;
    for name in [
        "framework.json",
        "scale.json",
        "hanzi.json",
        "vocabulary.json",
        "grammar.json",
        "calibration.json",
    ] {
        let original = directory.join("difficulty").join(name);
        fs::copy(&original, difficulty.join(name)).map_err(|error| io_error(&original, error))?;
    }
    let original = directory.join("difficulty/assessments.jsonl");
    append_records(
        &difficulty.join("assessments.jsonl"),
        existing(&original)?,
        &prepared.assessments,
    )?;
    // Check the live canonical digest again before declaring the detached candidate ready.
    write_json(
        &output.join("candidate-review.json"),
        &json!({"status":"pending_editorial_review","proposal_sha256":prepared.proposal_sha256,"baseline":index.baseline,"summary":prepared.summary,"active_installation_authorized":false}),
    )?;
    Ok(())
}
