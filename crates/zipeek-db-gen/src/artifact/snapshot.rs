use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use zipeek_db::native::{Connection, Parameters};

use super::{ArtifactError, queries};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogicalSnapshot {
    pub lexical: BTreeMap<String, Vec<String>>,
    pub graphic: BTreeMap<String, Vec<String>>,
    pub exercises: BTreeMap<String, Vec<String>>,
    pub world: BTreeMap<String, Vec<String>>,
    pub grammar_categories: Vec<String>,
    pub grammar_patterns: Vec<String>,
    pub grammar_pattern_categories: Vec<String>,
    pub grammar_pattern_relations: Vec<String>,
    pub graphic_indexing_schemes: Vec<String>,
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
    pub word_english_glosses: Vec<String>,
    pub word_summaries: Vec<String>,
    pub search_documents: Vec<String>,
    pub search_keys: Vec<String>,
    pub characters: Vec<String>,
    pub character_readings: Vec<String>,
    pub pinyin_syllable_candidates: Vec<String>,
    pub character_gloss_candidates: Vec<String>,
    pub word_characters: Vec<String>,
    pub ambient_characters: Vec<String>,
    pub categories: Vec<String>,
    pub parts_of_speech: Vec<String>,
    pub columns: Vec<String>,
    pub constraints: Vec<String>,
    pub indexes: Vec<String>,
}

pub fn read_snapshot(connection: &Connection) -> Result<LogicalSnapshot, ArtifactError> {
    let lexical = queries::LEXICAL_TABLES
        .iter()
        .map(|(name, query)| Ok(((*name).to_owned(), query_strings(connection, query, true)?)))
        .collect::<Result<BTreeMap<_, _>, ArtifactError>>()?;
    let graphic = queries::GRAPHIC_TABLES
        .iter()
        .map(|(name, query)| Ok(((*name).to_owned(), query_strings(connection, query, true)?)))
        .collect::<Result<BTreeMap<_, _>, ArtifactError>>()?;
    let exercises = queries::EXERCISE_TABLES
        .iter()
        .map(|(name, query)| Ok(((*name).to_owned(), query_strings(connection, query, true)?)))
        .collect::<Result<BTreeMap<_, _>, ArtifactError>>()?;
    let world = queries::WORLD_TABLES
        .iter()
        .map(|(name, query)| Ok(((*name).to_owned(), query_strings(connection, query, true)?)))
        .collect::<Result<BTreeMap<_, _>, ArtifactError>>()?;
    Ok(LogicalSnapshot {
        lexical,
        graphic,
        exercises,
        world,
        grammar_categories: query_strings(connection, queries::GRAMMAR_CATEGORIES, true)?,
        grammar_patterns: query_strings(connection, queries::GRAMMAR_PATTERNS, true)?,
        grammar_pattern_categories: query_strings(
            connection,
            queries::GRAMMAR_PATTERN_CATEGORIES,
            true,
        )?,
        grammar_pattern_relations: query_strings(
            connection,
            queries::GRAMMAR_PATTERN_RELATIONS,
            true,
        )?,

        graphic_indexing_schemes: query_strings(connection, queries::GRAPHIC_INDEXING_SCHEMES, true)?,
        radicals: query_strings(connection, queries::RADICALS, true)?,
        radical_forms: query_strings(connection, queries::RADICAL_FORMS, true)?,
        character_radicals: query_strings(connection, queries::CHARACTER_RADICALS, true)?,
        stroke_counts: query_strings(connection, queries::STROKE_COUNTS, true)?,
        stroke_references: query_strings(connection, queries::STROKE_REFERENCES, true)?,
        character_decompositions: query_strings(
            connection,
            queries::CHARACTER_DECOMPOSITIONS,
            true,
        )?,
        character_components: query_strings(connection, queries::CHARACTER_COMPONENTS, true)?,
        hanzi_build_layouts: query_strings(connection, queries::HANZI_BUILD_LAYOUTS, true)?,
        tables: query_strings(connection, queries::TABLES, false)?,
        rows: query_strings(connection, queries::ROWS, true)?,
        data_sources: query_strings(connection, queries::DATA_SOURCES, true)?,
        proverbs: query_strings(connection, queries::PROVERBS, true)?,
        word_english_glosses: query_strings(connection, queries::WORD_ENGLISH_GLOSSES, true)?,
        word_summaries: query_strings(connection, queries::WORD_SUMMARIES, true)?,
        search_documents: query_strings(connection, queries::SEARCH_DOCUMENTS, true)?,
        search_keys: query_strings(connection, queries::SEARCH_KEYS, true)?,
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
        word_characters: query_strings(connection, queries::WORD_CHARACTERS, true)?,
        ambient_characters: query_strings(
            connection,
            "SELECT to_json(ambient_characters)::VARCHAR FROM ambient_characters ORDER BY position",
            true,
        )?,
        categories: query_strings(connection, queries::CATEGORIES, true)?,
        parts_of_speech: query_strings(connection, queries::PARTS_OF_SPEECH, true)?,
        columns: query_strings(connection, queries::COLUMNS, false)?,
        constraints: query_strings(connection, queries::CONSTRAINTS, false)?,
        indexes: query_strings(connection, queries::INDEXES, true)?,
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
