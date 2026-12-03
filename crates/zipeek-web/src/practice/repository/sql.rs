use std::collections::BTreeSet;
use serde_json::{Value, json};
use zipeek_core::{HskSystem, WordId, practice::PracticeFilter};
use crate::platform::database::queries::exclude;

const HSK_WORDS: &str = r#"
SELECT *
FROM lexical_entries
WHERE (hsk2_level IS NOT NULL OR hsk3_level IS NOT NULL)
"#;

pub(super) fn filtered_query(
    filter: &PracticeFilter,
    exclusions: &BTreeSet<WordId>,
    widen: bool,
    any_pos: bool,
) -> (String, Vec<Value>) {
    let column = match filter.level.system() {
        HskSystem::Hsk2 => "hsk2_level",
        HskSystem::Hsk3 => "hsk3_level",
    };
    let level = filter.level.as_i32();
    let maximum = filter
        .level
        .system()
        .levels()
        .last()
        .expect("HSK system must have a supported level")
        .as_i32();
    let delta = i32::from(widen);
    let mut sql = format!(r#"
SELECT *
FROM lexical_entries
WHERE {column} BETWEEN ? AND ?
"#);
    let mut parameters = vec![
        json!((level - delta).max(1)),
        json!((level + delta).min(maximum)),
    ];
    if !any_pos && !filter.part_of_speech.is_empty() {
        sql.push_str(" AND (");
        let predicates = filter
            .part_of_speech
            .iter()
            .map(|pos| {
                parameters.push(json!(pos.as_str()));
                r#"EXISTS (
    SELECT 1
    FROM lexical_senses AS s
    JOIN lexical_sense_pos AS p ON p.sense_id = s.id
    WHERE s.entry_id = lexical_entries.id
        AND p.code = ?
)"#
            })
            .collect::<Vec<_>>();
        sql.push_str(&predicates.join(" OR "));
        sql.push(')');
    }
    exclude(&mut sql, &mut parameters, exclusions);
    sql.push_str(" ORDER BY id ASC");
    (sql, parameters)
}

pub(super) fn hsk_union(exclusions: &BTreeSet<WordId>) -> (String, Vec<Value>) {
    let mut sql = HSK_WORDS.to_owned();
    let mut parameters = Vec::new();
    exclude(&mut sql, &mut parameters, exclusions);
    sql.push_str("\nORDER BY id ASC");
    (sql, parameters)
}

pub(super) fn page(
    filter: &PracticeFilter,
    exclusions: &BTreeSet<WordId>,
    offset: u32,
    limit: u32,
) -> (String, Vec<Value>) {
    let (mut sql, mut parameters) = filtered_query(filter, exclusions, false, false);
    sql.push_str("\nLIMIT ? OFFSET ?");
    parameters.extend([json!(limit), json!(offset)]);
    (sql, parameters)
}
