mod queries;
mod repository;
mod sense_records;

use std::time::Instant;

use zipeek_core::Word;
use zipeek_db::native::Connection;

use crate::bulk::BULK_ROWS;
use crate::database::{DatabaseSession, Transaction};

use super::{CharacterReading, ImportError, SourceSense, enrichment::enrich_dictionary};
use repository::{insert_batch, insert_senses, populate_memberships};

pub fn insert_words(connection: &Connection, words: &[Word]) -> Result<(), ImportError> {
    insert_dictionary(connection, words, &[])
}

pub fn insert_dictionary(
    connection: &Connection,
    words: &[Word],
    senses: &[SourceSense],
) -> Result<(), ImportError> {
    insert_full_dictionary(connection, words, senses, &[])
}

pub fn insert_full_dictionary(
    connection: &Connection,
    words: &[Word],
    senses: &[SourceSense],
    readings: &[CharacterReading],
) -> Result<(), ImportError> {
    let mut transaction = DatabaseSession::new(connection)
        .transaction()
        .map_err(|source| ImportError::Insert { word_id: None, source })?;
    let started = Instant::now();
    tracing::info!(
        batch_rows = BULK_ROWS,
        words = words.len(),
        senses = senses.len(),
        readings = readings.len(),
        "Starting dictionary insertion"
    );
    let result = insert_batch(transaction.connection(), words)
        .and_then(|()| {
            tracing::info!("Populating word memberships");
            populate_memberships(transaction.connection())
        })
        .and_then(|()| {
            tracing::info!("Inserting dictionary senses");
            insert_senses(transaction.connection(), senses)
        })
        .and_then(|()| {
            tracing::info!("Inserting character readings");
            insert_character_readings(transaction.connection(), readings)
        })
        .and_then(|()| {
            tracing::info!("Enriching character and vocabulary relationships");
            enrich_dictionary(transaction.connection(), words, senses, readings)
        })
        .and_then(|()| transaction.commit().map_err(|source| ImportError::Insert {
            word_id: None,
            source,
        }));

    result.or_else(|error| rollback(&mut transaction, error))?;
    let elapsed = started.elapsed();
    let rows = words.len() + senses.len() + readings.len();
    tracing::info!(
        elapsed_ms = elapsed.as_millis() as u64,
        primary_rows = rows,
        primary_rows_per_second = rows as f64 / elapsed.as_secs_f64().max(f64::EPSILON),
        "Dictionary insertion committed"
    );
    Ok(())
}

fn rollback(transaction: &mut Transaction<'_>, original: ImportError) -> Result<(), ImportError> {
    match transaction.rollback() {
        Ok(()) => Err(original),
        Err(rollback) => Err(ImportError::Rollback {
            original: Box::new(original),
            rollback,
        }),
    }
}

pub fn insert_character_readings(
    connection: &Connection,
    readings: &[CharacterReading],
) -> Result<(), ImportError> {
    repository::insert_character_readings(connection, readings)
}

const PROGRESS_INTERVAL: usize = 32_768;

pub(super) fn report_progress(stage: &str, completed: usize, total: usize) {
    if completed % PROGRESS_INTERVAL == 0 || completed == total {
        tracing::info!(stage, completed, total, "Dictionary insertion progress");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_core::PartOfSpeech;

    #[test]
    fn part_of_speech_serialization_matches_database_values() {
        use repository::serialize_part_of_speech;
        assert_eq!(serialize_part_of_speech(&[]), None);
        assert_eq!(
            serialize_part_of_speech(&[PartOfSpeech::Noun]),
            Some("noun".to_owned()),
        );
        assert_eq!(
            serialize_part_of_speech(&[PartOfSpeech::Noun, PartOfSpeech::Verb]),
            Some("noun,verb".to_owned()),
        );
    }

    #[test]
    fn bulk_statement_uses_unique_positional_parameters() {
        use crate::bulk::{BULK_ROWS, bulk_sql};
        assert_eq!(
            bulk_sql("INSERT INTO t (a, b)", 2, 2),
            "INSERT INTO t (a, b) VALUES ($1,$2),($3,$4)"
        );
        assert!(BULK_ROWS > 1);
        assert!(PROGRESS_INTERVAL > 0);
    }

    #[test]
    fn sense_derivation_preserves_reference_and_qualifier_semantics() {
        use super::sense_records::DerivedSenses;
        let empty = DerivedSenses::from_senses(&[]);
        assert!(empty.displays.is_empty());
        assert!(empty.qualifiers.is_empty());
        assert!(empty.relations.is_empty());
    }
}
