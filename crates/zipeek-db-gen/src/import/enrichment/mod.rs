mod queries;

use std::{collections::BTreeSet, fs};

use sha2::{Digest, Sha256};
use zipeek_core::Word;
use zipeek_db::native::{Connection, Error, Parameters, QueryParameter};

use crate::bulk::{BULK_ROWS, bulk_sql};

use super::{
    CharacterReading, ImportError, SourceSense,
    relationship_csv::bundled_source_path,
    storage::report_progress,
};

fn insert_error(source: Error) -> ImportError {
    ImportError::Insert {
        word_id: None,
        source,
    }
}

#[derive(Default)]
struct SnapshotFingerprint(Sha256);

impl SnapshotFingerprint {
    fn digest(&mut self, value: &str) {
        self.0.update((value.len() as u64).to_be_bytes());
        self.0.update(value.as_bytes());
    }

    fn finish(self) -> String {
        hex::encode(self.0.finalize())
    }
}

pub(super) fn enrich_dictionary(
    connection: &Connection,
    words: &[Word],
    senses: &[SourceSense],
    readings: &[CharacterReading],
) -> Result<(), ImportError> {
    let mut occurrences: Vec<(i32, i32, String)> = Vec::new();
    let mut candidates: Vec<(i32, String, String)> = Vec::with_capacity(words.len());
    let mut characters = BTreeSet::new();
    let mut fingerprint = SnapshotFingerprint::default();
    for word in words {
        let word_id = word.id.as_i32();
        fingerprint.digest(&word.simplified);
        fingerprint.digest(&word.pinyin);
        fingerprint.digest(word.pinyin_numeric.as_deref().unwrap_or(""));
        fingerprint.digest(word.traditional.as_deref().unwrap_or(""));
        fingerprint.digest(word.english.as_deref().unwrap_or(""));
        fingerprint.digest(&format!("{:?}", word.part_of_speech));
        fingerprint.digest(&format!("{:?}", word.hsk2_level));
        fingerprint.digest(&format!("{:?}", word.hsk3_level));
        fingerprint.digest(&format!("{:?}", word.frequency));
        for (index, character) in word.simplified.chars().enumerate() {
            let text = character.to_string();
            characters.insert(character);
            let position = (index + 1) as i32;
            occurrences.push((word_id, position, text));
        }
        let reading = word.pinyin_numeric.as_deref().unwrap_or(&word.pinyin);
        let candidate_key = format!(
            "{}:{}:{}",
            word.simplified.chars().count(),
            word.simplified,
            reading
        );
        candidates.push((word_id, reading.to_owned(), candidate_key));
    }
    let chars: Vec<(String, i32)> = characters
        .iter()
        .map(|character| (character.to_string(), *character as u32 as i32))
        .collect();
    for chunk in chars.chunks(BULK_ROWS) {
        let sql = bulk_sql(queries::INSERT_CHARACTER, 2, chunk.len());
        let stmt = connection.prepare(&sql, true).map_err(insert_error)?;
        let mut params: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 2);
        for row in chunk {
            params.extend_from_slice(&[&row.0, &row.1]);
        }
        stmt.execute(Parameters::Positional(&params))
            .and_then(|mut result| result.drain())
            .map_err(insert_error)?;
    }
    for (index, chunk) in occurrences.chunks(BULK_ROWS).enumerate() {
        let sql = bulk_sql(queries::INSERT_WORD_CHARACTER, 3, chunk.len());
        let stmt = connection.prepare(&sql, true).map_err(insert_error)?;
        let mut params: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 3);
        for row in chunk {
            params.extend_from_slice(&[&row.0, &row.1, &row.2]);
        }
        stmt.execute(Parameters::Positional(&params))
            .and_then(|mut result| result.drain())
            .map_err(insert_error)?;
        report_progress(
            "character occurrences",
            ((index + 1) * BULK_ROWS).min(occurrences.len()),
            occurrences.len(),
        );
    }
    for (index, chunk) in candidates.chunks(BULK_ROWS).enumerate() {
        let sql = bulk_sql(queries::INSERT_VOCABULARY_IDENTITY, 4, chunk.len());
        let status = "unresolved";
        let stmt = connection.prepare(&sql, true).map_err(insert_error)?;
        let mut params: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 4);
        for row in chunk {
            params.extend_from_slice(&[&row.0, &row.1, &row.2, &status]);
        }
        stmt.execute(Parameters::Positional(&params))
            .and_then(|mut result| result.drain())
            .map_err(insert_error)?;
        report_progress(
            "enrichment",
            ((index + 1) * BULK_ROWS).min(candidates.len()),
            candidates.len(),
        );
    }
    for sense in senses {
        fingerprint.digest(&sense.word_id.as_i32().to_string());
        fingerprint.digest(&sense.sense_order.to_string());
        fingerprint.digest(&sense.gloss);
        fingerprint.digest(&sense.source);
        fingerprint.digest(&sense.source_ref.to_string());
        fingerprint.digest(&sense.source_gloss_order.to_string());
    }
    for reading in readings {
        fingerprint.digest(&reading.character);
        fingerprint.digest(&reading.traditional);
        fingerprint.digest(&reading.pinyin_numeric);
        fingerprint.digest(&reading.source_line.to_string());
    }
    connection
        .execute(queries::INSERT_PINYIN_CANDIDATES, Parameters::None)
        .map_err(insert_error)?;
    connection
        .execute(queries::INSERT_CHARACTER_GLOSSES, Parameters::None)
        .map_err(insert_error)?;
    let path = bundled_source_path();
    let relationships = fs::read_to_string(&path).map_err(|source| {
        ImportError::RelationshipSourceIo {
            path,
            source,
        }
    })?;
    fingerprint.digest(&relationships);
    let snapshot_fingerprint = fingerprint.finish();
    let word_count = words.len() as i32;
    let sense_count = senses.len() as i32;
    connection
        .execute(
            queries::INSERT_DICTIONARY_VERSION,
            Parameters::Positional(&[&snapshot_fingerprint, &word_count, &sense_count]),
        )
        .map_err(insert_error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_prefix_prevents_field_boundary_collisions() {
        let mut first = SnapshotFingerprint::default();
        first.digest("ab");
        first.digest("c");

        let mut second = SnapshotFingerprint::default();
        second.digest("a");
        second.digest("bc");

        assert_ne!(first.finish(), second.finish());
    }

    #[test]
    fn fingerprint_is_deterministic() {
        let mut first = SnapshotFingerprint::default();
        first.digest("汉字");
        let mut second = SnapshotFingerprint::default();
        second.digest("汉字");
        assert_eq!(first.finish(), second.finish());
    }
}
