use std::collections::BTreeSet;
use serde_json::{Value, json};
use zipeek_core::{HskSystem, WordId};
use crate::platform::database::queries::exclude;

pub(super) const CHARACTER_PINYIN: &str = r#"
SELECT
    character,
    traditional,
    pinyin_numeric
FROM character_readings
WHERE character = ?
ORDER BY pinyin_numeric
"#;

pub(super) const WORD_RELATIONS: &str = r#"
SELECT DISTINCT
    r.kind AS relation_type,
    target.simplified AS target_simplified,
    '' AS source_annotation
FROM lexical_relations AS r
JOIN lexical_entries AS target ON target.id = r.target_entry_id
WHERE r.entry_id = ?
ORDER BY relation_type, target_simplified
"#;

pub(super) const WORD_CATEGORIES: &str = r#"
SELECT DISTINCT
    c.label AS category
FROM lexical_senses AS s
JOIN lexical_sense_categories AS sc ON sc.sense_id = s.id
JOIN categories AS c ON c.id = sc.category_id
WHERE s.entry_id = ?
ORDER BY c.label
"#;

pub(super) const WORD_BY_ID: &str = r#"
SELECT *
FROM lexical_entries
WHERE id = ?
ORDER BY id ASC
"#;

pub(super) const LOOKUP_HANZI: &str = r#"
SELECT w.*
FROM lexical_entries AS w
WHERE EXISTS (
    SELECT 1
    FROM word_search_keys AS k
    WHERE k.word_id = w.id
        AND (k.simplified = ? OR k.traditional = ?)
)
ORDER BY w.id ASC
"#;

pub(super) const LOOKUP_PINYIN: &str = r#"
SELECT *
FROM lexical_entries
WHERE pinyin = ? OR pinyin_numeric = ?
ORDER BY id ASC
"#;

const HSK_COUNT: &str = r#"
SELECT CAST(count(*) AS INTEGER) AS count
FROM lexical_entries
WHERE (hsk2_level IS NOT NULL OR hsk3_level IS NOT NULL)
"#;

const HSK_WORDS: &str = r#"
SELECT *
FROM lexical_entries
WHERE (hsk2_level IS NOT NULL OR hsk3_level IS NOT NULL)
"#;

pub(super) fn character_readings(placeholders: &str) -> String {
    format!(r#"
SELECT
    character,
    traditional,
    pinyin_numeric
FROM character_readings
WHERE character IN ({placeholders})
ORDER BY character, pinyin_numeric
"#)
}

pub(super) fn word_readings(placeholders: &str) -> String {
    format!(r#"
SELECT DISTINCT
    simplified,
    pinyin_numeric
FROM lexical_entries
WHERE simplified IN ({placeholders})
    AND pinyin_numeric IS NOT NULL
ORDER BY simplified, pinyin_numeric
"#)
}

pub(super) fn display_definition(sense_text: &str) -> String {
    format!(r#"
SELECT string_agg(definition, '|' ORDER BY sense_order) AS definition
FROM ({sense_text}) AS d
WHERE entry_id = ?
"#)
}

pub(super) fn translation_words(system: HskSystem) -> String {
    let column = hsk_column(system);
    format!(r#"
SELECT *
FROM lexical_entries
WHERE {column} = ?
    AND length(simplified) BETWEEN 1 AND 8
ORDER BY id ASC
LIMIT 512
"#)
}

pub(super) fn words_by_ids(placeholders: &str) -> String {
    format!(r#"
SELECT *
FROM lexical_entries
WHERE id IN ({placeholders})
ORDER BY id ASC
"#)
}

pub(super) fn words_by_simplified(placeholders: &str) -> String {
    format!(r#"
SELECT *
FROM lexical_entries
WHERE simplified IN ({placeholders})
ORDER BY id ASC
"#)
}

pub(super) fn game_words(system: HskSystem) -> String {
    let column = hsk_column(system);
    format!(r#"
SELECT w.*
FROM lexical_entries AS w
WHERE w.{column} = ?
ORDER BY hash(w.id)
LIMIT 400
"#)
}

fn hsk_column(system: HskSystem) -> &'static str {
    match system {
        HskSystem::Hsk2 => "hsk2_level",
        HskSystem::Hsk3 => "hsk3_level",
    }
}

pub(super) fn count_words(exclusions: &BTreeSet<WordId>) -> (String, Vec<Value>) {
    let mut sql = HSK_COUNT.to_owned();
    let mut parameters = Vec::new();
    exclude(&mut sql, &mut parameters, exclusions);
    (sql, parameters)
}

pub(super) fn word_at_offset(
    offset: u32,
    exclusions: &BTreeSet<WordId>,
) -> (String, Vec<Value>) {
    let mut sql = HSK_WORDS.to_owned();
    let mut parameters = Vec::new();
    exclude(&mut sql, &mut parameters, exclusions);
    sql.push_str("\nORDER BY id ASC\nLIMIT 1 OFFSET ?");
    parameters.push(json!(offset));
    (sql, parameters)
}

pub(super) const AMBIENT_VOCABULARY: &str = r#"
SELECT simplified
FROM (
    SELECT DISTINCT simplified
    FROM lexical_entries
    WHERE length(simplified) BETWEEN 1 AND 4
        AND regexp_full_match(simplified, '[一-龯㐀-䶿]+')
) AS candidates
ORDER BY random()
LIMIT 100
"#;
