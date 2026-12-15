use zipeek_core::cedict::normalize_pronunciation;
use std::{fs, path::Path};

use zipeek_data_protocol::{Dictionary, ReviewStatus, SenseId};
use zipeek_ai_protocol::prompts::visual_representation as prompt;
use zipeek_data_protocol::visual::*;

use crate::{
    digest::sha256_hex,
    error::Result,
    jsonl::{io_error, read_json, read_records, write_json, write_records},
};

pub fn read_dataset(directory: &Path) -> Result<VisualDataset> {
    Ok(VisualDataset {
        methodology: read_json(&directory.join("methodology.json"))?,
        families: read_records(&directory.join("families.jsonl"))?,
        representations: read_records(&directory.join("representations.jsonl"))?,
        assessments: read_records(&directory.join("assessments.jsonl"))?,
    })
}

pub fn verify(dictionary: &Dictionary) -> Result<()> {
    if let Some(visual) = &dictionary.visual {
        visual.verify_fingerprints(&dictionary.entries, sha256_hex, normalize_pronunciation)?;
    }
    Ok(())
}

pub fn write_dataset(directory: &Path, dataset: &VisualDataset) -> Result<()> {
    fs::create_dir(directory).map_err(|error| io_error(directory, error))?;
    let mut dataset = dataset.clone();
    dataset.canonicalize();
    write_json(&directory.join("methodology.json"), &dataset.methodology)?;
    write_records(&directory.join("families.jsonl"), &dataset.families)?;
    write_records(&directory.join("representations.jsonl"), &dataset.representations)?;
    write_records(&directory.join("assessments.jsonl"), &dataset.assessments)
}

pub fn print_audit(dictionary: &Dictionary) {
    let Some(visual) = &dictionary.visual else { return };
    let senses = dictionary.entries.iter().map(|entry| entry.senses.len()).sum::<usize>();
    let reviewed = visual.assessments.iter().filter(|record| record.review_status == ReviewStatus::Reviewed).count();
    let pending = visual.assessments.len() - reviewed;
    println!(
        "Visual methodology v{}: {} families; {} reusable subjects; {} reviewed sense assessments; {} pending assessments; {} unassessed senses (not an eligibility count)",
        visual.methodology.version, visual.families.len(), visual.representations.len(), reviewed, pending,
        senses.saturating_sub(visual.assessments.len()),
    );
}

pub fn invalidate_changed(dictionary: &mut Dictionary) -> Result<Vec<SenseId>> {
    let Some(visual) = &mut dictionary.visual else { return Ok(Vec::new()) };
    let stale = visual.stale_senses(&dictionary.entries, sha256_hex, normalize_pronunciation)?;
    visual.assessments.retain(|record| !stale.contains(&record.sense_id));
    Ok(stale.into_iter().collect())
}

pub fn response_schema(methodology: &VisualMethodology) -> serde_json::Value {
    prompt::schema(
        methodology.max_subject_chars as usize,
        methodology.max_rationale_chars as usize,
        methodology.max_family_memberships as usize,
        methodology.max_representations as usize,
        MAX_FAMILY_LABEL_CHARS,
        MAX_FAMILY_DEFINITION_CHARS,
    )
}
