use serde::{Deserialize, Serialize};
use zipeek_db::native::{Connection, Parameters};

use super::{ArtifactError, queries};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogicalSnapshot {
    pub grammar_categories: Vec<String>,
    pub grammar_patterns: Vec<String>,
    pub grammar_pattern_categories: Vec<String>,
    pub grammar_pattern_relations: Vec<String>,
    pub radicals: Vec<String>,
    pub radical_forms: Vec<String>,
    pub character_radicals: Vec<String>,
    pub stroke_counts: Vec<String>,
    pub stroke_references: Vec<String>,
    pub character_decompositions: Vec<String>,
    pub character_components: Vec<String>,
    pub hanzi_build_layouts: Vec<String>,
    pub tables: Vec<String>,
    pub rows: Vec<String>,
    pub data_sources: Vec<String>,
    pub proverbs: Vec<String>,
    pub search_documents: Vec<String>,
    pub search_keys: Vec<String>,
    pub dictionary_versions: Vec<String>,
    pub vocabulary_identities: Vec<String>,
    pub characters: Vec<String>,
    pub character_readings: Vec<String>,
    pub pinyin_syllable_candidates: Vec<String>,
    pub character_gloss_candidates: Vec<String>,
    pub word_characters: Vec<String>,
    pub word_relations: Vec<String>,
    pub hsk_memberships: Vec<String>,
    pub pos_memberships: Vec<String>,
    pub senses: Vec<String>,
    pub sense_display: Vec<String>,
    pub sense_qualifiers: Vec<String>,
    pub sense_relations: Vec<String>,
    pub categories: Vec<String>,
    pub parts_of_speech: Vec<String>,
    pub classification_runs: Vec<String>,
    pub sense_pos: Vec<String>,
    pub sense_categories: Vec<String>,
    pub columns: Vec<String>,
    pub constraints: Vec<String>,
    pub indexes: Vec<String>,
}

pub fn read_snapshot(connection: &Connection) -> Result<LogicalSnapshot, ArtifactError> {
    Ok(LogicalSnapshot {
        grammar_categories: query_strings(connection, queries::GRAMMAR_CATEGORIES, true)?,
        grammar_patterns: query_strings(connection, queries::GRAMMAR_PATTERNS, true)?,
        grammar_pattern_categories: query_strings(connection, queries::GRAMMAR_PATTERN_CATEGORIES, true)?,
        grammar_pattern_relations: query_strings(connection, queries::GRAMMAR_PATTERN_RELATIONS, true)?,

        radicals: query_strings(connection, queries::RADICALS, true)?,
        radical_forms: query_strings(connection, queries::RADICAL_FORMS, true)?,
        character_radicals: query_strings(connection, queries::CHARACTER_RADICALS, true)?,
        stroke_counts: query_strings(connection, queries::STROKE_COUNTS, true)?,
        stroke_references: query_strings(connection, queries::STROKE_REFERENCES, true)?,
        character_decompositions: query_strings(connection, queries::CHARACTER_DECOMPOSITIONS, true)?,
        character_components: query_strings(connection, queries::CHARACTER_COMPONENTS, true)?,
        hanzi_build_layouts: query_strings(connection, queries::HANZI_BUILD_LAYOUTS, true)?,
        tables: query_strings(connection, queries::TABLES, false)?,
        rows: query_strings(connection, queries::ROWS, true)?,
        data_sources: query_strings(connection, queries::DATA_SOURCES, true)?,
        proverbs: query_strings(connection, queries::PROVERBS, true)?,
        search_documents: query_strings(connection, queries::SEARCH_DOCUMENTS, true)?,
        search_keys: query_strings(connection, queries::SEARCH_KEYS, true)?,
        dictionary_versions: query_strings(connection, queries::DICTIONARY_VERSIONS, true)?,
        vocabulary_identities: query_strings(connection, queries::VOCABULARY_IDENTITIES, true)?,
        characters: query_strings(connection, queries::CHARACTERS, true)?,
        pinyin_syllable_candidates: query_strings(
            connection,
            queries::PINYIN_SYLLABLE_CANDIDATES,
            true,
        )?,
        character_gloss_candidates: query_strings(
            connection,
            queries::CHARACTER_GLOSS_CANDIDATES,
            true,
        )?,
        character_readings: query_strings(connection, queries::CHARACTER_READINGS, true)?,
        word_relations: query_strings(connection, queries::WORD_RELATIONS, true)?,
        word_characters: query_strings(connection, queries::WORD_CHARACTERS, true)?,
        hsk_memberships: query_strings(connection, queries::HSK_MEMBERSHIPS, true)?,
        pos_memberships: query_strings(connection, queries::POS_MEMBERSHIPS, true)?,
        senses: query_strings(connection, queries::SENSES, true)?,
        sense_display: query_strings(connection, queries::SENSE_DISPLAY, true)?,
        sense_qualifiers: query_strings(connection, queries::SENSE_QUALIFIERS, true)?,
        sense_relations: query_strings(connection, queries::SENSE_RELATIONS, true)?,
        categories: query_strings(connection, queries::CATEGORIES, true)?,
        parts_of_speech: query_strings(connection, queries::PARTS_OF_SPEECH, true)?,
        classification_runs: query_strings(connection, queries::CLASSIFICATION_RUNS, true)?,
        sense_pos: query_strings(connection, queries::SENSE_POS, true)?,
        sense_categories: query_strings(connection, queries::SENSE_CATEGORIES, true)?,
        columns: query_strings(connection, queries::COLUMNS, false)?,
        constraints: query_strings(connection, queries::CONSTRAINTS, false)?,
        indexes: query_strings(connection, queries::INDEXES, false)?,
    })
}

fn query_strings(
    connection: &Connection,
    query: &'static str,
    allow_empty: bool,
) -> Result<Vec<String>, ArtifactError> {
    let failed = |source| ArtifactError::Query {
        query: query.to_owned(),
        source,
    };
    let mut result = connection.query(query, Parameters::None).map_err(failed)?;
    let mut values = Vec::new();
    while let Some(chunk) = result.next_chunk().map_err(failed)? {
        let reader = chunk
            .get_vector_at::<String>(0)
            .map_err(failed)?
            .reader()
            .map_err(failed)?;
        for value in reader.iter() {
            values.push(
                value
                    .ok_or(ArtifactError::MissingValue { query })?
                    .to_owned(),
            );
        }
    }
    if values.is_empty() && !allow_empty {
        return Err(ArtifactError::MissingValue { query });
    }
    Ok(values)
}
