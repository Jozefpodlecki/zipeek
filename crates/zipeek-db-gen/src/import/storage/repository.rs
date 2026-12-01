use zipeek_core::{PartOfSpeech, Word};
use zipeek_db::native::{Connection, Parameters, QueryParameter};

use crate::bulk::{BULK_ROWS, bulk_sql};

use super::super::{CharacterReading, ImportError, SourceSense};
use super::queries::{
    INSERT_DISPLAY, INSERT_QUALIFIER, INSERT_READING, INSERT_RELATION, INSERT_SENSE,
    INSERT_WORD, POPULATE_MEMBERSHIPS,
};
use super::report_progress;
use super::sense_records::DerivedSenses;

pub(super) fn serialize_part_of_speech(values: &[PartOfSpeech]) -> Option<String> {
    (!values.is_empty()).then(|| {
        values
            .iter()
            .map(|value| value.as_str())
            .collect::<Vec<_>>()
            .join(",")
    })
}

const SINGLE_ROW_THRESHOLD: usize = 256;

pub(super) fn insert_batch(connection: &Connection, words: &[Word]) -> Result<(), ImportError> {
    if words.len() < SINGLE_ROW_THRESHOLD {
        return insert_batch_single_row(connection, words);
    }
    for (batch_index, chunk) in words.chunks(BULK_ROWS).enumerate() {
        let ids: Vec<i32> = chunk.iter().map(|word| word.id.as_i32()).collect();
        let pos: Vec<Option<String>> = chunk
            .iter()
            .map(|word| serialize_part_of_speech(&word.part_of_speech))
            .collect();
        let old: Vec<Option<i32>> = chunk
            .iter()
            .map(|word| word.hsk2_level.map(|level| level.as_i32()))
            .collect();
        let new: Vec<Option<i32>> = chunk
            .iter()
            .map(|word| word.hsk3_level.map(|level| level.as_i32()))
            .collect();
        let mut params: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 10);
        for (index, word) in chunk.iter().enumerate() {
            params.extend_from_slice(&[
                &ids[index],
                &word.simplified,
                &word.traditional,
                &word.pinyin,
                &word.pinyin_numeric,
                &word.english,
                &pos[index],
                &old[index],
                &new[index],
                &word.frequency,
            ]);
        }
        let sql = bulk_sql(INSERT_WORD, 10, chunk.len());
        let statement = connection
            .prepare(&sql, true)
            .map_err(|source| ImportError::Insert {
                word_id: None,
                source,
            })?;
        statement
            .execute(Parameters::Positional(&params))
            .and_then(|mut result| result.drain())
            .map_err(|source| ImportError::Insert {
                word_id: (chunk.len() == 1).then_some(ids[0]),
                source,
            })?;
        report_progress(
            "words",
            ((batch_index + 1) * BULK_ROWS).min(words.len()),
            words.len(),
        );
    }
    Ok(())
}

fn insert_batch_single_row(connection: &Connection, words: &[Word]) -> Result<(), ImportError> {
    let statement =
        connection
            .prepare(&bulk_sql(INSERT_WORD, 10, 1), true)
            .map_err(|source| ImportError::Insert {
                word_id: None,
                source,
            })?;
    for (index, word) in words.iter().enumerate() {
        let pos = serialize_part_of_speech(&word.part_of_speech);
        let old = word.hsk2_level.map(|level| level.as_i32());
        let new = word.hsk3_level.map(|level| level.as_i32());
        let result = statement.execute(Parameters::Positional(&[
            &word.id.as_i32(),
            &word.simplified,
            &word.traditional,
            &word.pinyin,
            &word.pinyin_numeric,
            &word.english,
            &pos,
            &old,
            &new,
            &word.frequency,
        ]));
        result
            .and_then(|mut result| result.drain())
            .map_err(|source| ImportError::Insert {
                word_id: Some(word.id.as_i32()),
                source,
            })?;
        report_progress("words", index + 1, words.len());
    }
    Ok(())
}

pub(super) fn populate_memberships(connection: &Connection) -> Result<(), ImportError> {
    for query in POPULATE_MEMBERSHIPS {
        connection
            .execute(query, Parameters::None)
            .map_err(|source| ImportError::Insert {
                word_id: None,
                source,
            })?;
    }
    Ok(())
}

fn insert_derived_senses(
    connection: &Connection,
    rows: &DerivedSenses,
) -> Result<(), ImportError> {
    for chunk in rows.displays.chunks(BULK_ROWS) {
        let sql = bulk_sql(INSERT_DISPLAY, 5, chunk.len());
        let statement = connection
            .prepare(&sql, true)
            .map_err(|source| ImportError::Insert {
                word_id: None,
                source,
            })?;
        let mut params: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 5);
        for row in chunk {
            params.extend_from_slice(&[
                &row.word_id, &row.sense_order, &row.definition, &row.derivation, &row.kind,
            ]);
        }
        statement
            .execute(Parameters::Positional(&params))
            .and_then(|mut result| result.drain())
            .map_err(|source| ImportError::Insert {
                word_id: None,
                source,
            })?;
    }
    for chunk in rows.qualifiers.chunks(BULK_ROWS) {
        let sql = bulk_sql(INSERT_QUALIFIER, 6, chunk.len());
        let statement = connection
            .prepare(&sql, true)
            .map_err(|source| ImportError::Insert {
                word_id: None,
                source,
            })?;
        let mut params: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 6);
        let method = "explicit_source_annotation";
        for row in chunk {
            params.extend_from_slice(&[
                &row.word_id, &row.sense_order, &row.kind, &row.code,
                &row.annotation, &method,
            ]);
        }
        statement
            .execute(Parameters::Positional(&params))
            .and_then(|mut result| result.drain())
            .map_err(|source| ImportError::Insert {
                word_id: None,
                source,
            })?;
    }
    for chunk in rows.relations.chunks(BULK_ROWS) {
        let sql = bulk_sql(INSERT_RELATION, 9, chunk.len());
        let statement = connection
            .prepare(&sql, true)
            .map_err(|source| ImportError::Insert {
                word_id: None,
                source,
            })?;
        let mut params: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 9);
        let relation_order = 1_i32;
        let method = "explicit_source_annotation";
        for row in chunk {
            params.extend_from_slice(&[
                &row.word_id, &row.sense_order, &relation_order,
                &row.relation_type, &row.target_simplified, &row.target_traditional,
                &row.target_pinyin, &row.source_annotation, &method,
            ]);
        }
        statement
            .execute(Parameters::Positional(&params))
            .and_then(|mut result| result.drain())
            .map_err(|source| ImportError::Insert {
                word_id: None,
                source,
            })?;
    }
    Ok(())
}

pub(super) fn insert_senses(
    connection: &Connection,
    senses: &[SourceSense],
) -> Result<(), ImportError> {
    for (batch_index, chunk) in senses.chunks(BULK_ROWS).enumerate() {
        let ids: Vec<i32> = chunk.iter().map(|sense| sense.word_id.as_i32()).collect();
        let mut params: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 6);
        for (index, sense) in chunk.iter().enumerate() {
            params.extend_from_slice(&[
                &ids[index], &sense.sense_order, &sense.gloss, &sense.source,
                &sense.source_ref, &sense.source_gloss_order,
            ]);
        }
        let sql = bulk_sql(INSERT_SENSE, 6, chunk.len());
        let statement = connection
            .prepare(&sql, true)
            .map_err(|source| ImportError::Insert {
                word_id: None,
                source,
            })?;
        statement.execute(Parameters::Positional(&params))
            .and_then(|mut result| result.drain())
            .map_err(|source| ImportError::Insert {
                word_id: (chunk.len() == 1).then_some(ids[0]),
                source,
            })?;
        report_progress(
            "raw senses",
            ((batch_index + 1) * BULK_ROWS).min(senses.len()),
            senses.len(),
        );
    }
    for (index, chunk) in senses.chunks(BULK_ROWS).enumerate() {
        insert_derived_senses(connection, &DerivedSenses::from_senses(chunk))?;
        report_progress(
            "senses",
            ((index + 1) * BULK_ROWS).min(senses.len()),
            senses.len(),
        );
    }
    Ok(())
}

pub fn insert_character_readings(
    connection: &Connection,
    readings: &[CharacterReading],
) -> Result<(), ImportError> {
        for (batch_index, chunk) in readings.chunks(BULK_ROWS).enumerate() {
        let mut params: Vec<&dyn QueryParameter> = Vec::with_capacity(chunk.len() * 4);
        for reading in chunk {
            params.extend_from_slice(&[
                &reading.character,
                &reading.traditional,
                &reading.pinyin_numeric,
                &reading.source_line,
            ]);
        }
        let sql = bulk_sql(INSERT_READING, 4, chunk.len());
        let statement = connection
            .prepare(&sql, true)
            .map_err(|source| ImportError::Insert {
                word_id: None,
                source,
            })?;
        statement
            .execute(Parameters::Positional(&params))
            .and_then(|mut result| result.drain())
            .map_err(|source| ImportError::Insert {
                word_id: None,
                source,
            })?;
        report_progress(
            "readings",
            ((batch_index + 1) * BULK_ROWS).min(readings.len()),
            readings.len(),
        );
    }
    Ok(())
}

