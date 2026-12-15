pub const SENSE_TEXT: &str = r#"
SELECT
    s.entry_id,
    s.id AS sense_id,
    s.sense_order,
    coalesce(
        nullif(string_agg(g.gloss, '; ' ORDER BY g.gloss_order), ''),
        s.definition,
        s.definition_zh
    ) AS definition
FROM lexical_senses AS s
LEFT JOIN lexical_glosses AS g ON g.sense_id = s.id
GROUP BY
    s.entry_id,
    s.id,
    s.sense_order,
    s.definition,
    s.definition_zh
"#;

#[derive(Clone, Copy)]
pub enum MeaningSelection {
    All,
    First,
}

impl MeaningSelection {
    pub fn expression(self) -> String {
        let column = match self {
            Self::All => "english",
            Self::First => "first_english",
        };
        format!("(SELECT s.{column} FROM word_summaries AS s WHERE s.word_id = w.id)")
    }
}

pub fn word_summary_rows(entries_sql: &str) -> String {
    format!(
        r#"
WITH selected AS MATERIALIZED ({entries_sql}),
sense_text AS MATERIALIZED (
    SELECT
        s.entry_id,
        s.id AS sense_id,
        s.sense_order,
        coalesce(
            nullif(string_agg(g.gloss, '; ' ORDER BY g.gloss_order), ''),
            s.definition,
            s.definition_zh
        ) AS definition
    FROM selected AS e
    JOIN lexical_senses AS s ON s.entry_id = e.id
    LEFT JOIN lexical_glosses AS g ON g.sense_id = s.id
    GROUP BY s.entry_id, s.id, s.sense_order, s.definition, s.definition_zh
), meanings AS (
    SELECT entry_id,
        string_agg(definition, '|' ORDER BY sense_order, sense_id) AS english,
        first(definition ORDER BY sense_order, sense_id)
            FILTER (WHERE definition IS NOT NULL) AS first_english
    FROM sense_text
    GROUP BY entry_id
), positions AS (
    SELECT s.entry_id, string_agg(DISTINCT p.code, ',' ORDER BY p.code) AS part_of_speech
    FROM selected AS e
    JOIN lexical_senses AS s ON s.entry_id = e.id
    JOIN lexical_sense_pos AS p ON p.sense_id = s.id
    GROUP BY s.entry_id
)
SELECT e.id AS word_id, m.english, m.first_english, p.part_of_speech
FROM selected AS e
LEFT JOIN meanings AS m ON m.entry_id = e.id
LEFT JOIN positions AS p ON p.entry_id = e.id
"#
    )
}

pub fn word_english_gloss_rows(entries_sql: &str) -> String {
    format!(
        r#"
SELECT DISTINCT s.entry_id AS word_id, lower(g.gloss) AS normalized_gloss
FROM ({entries_sql}) AS e
JOIN lexical_senses AS s ON s.entry_id = e.id
JOIN lexical_glosses AS g ON g.sense_id = s.id
"#
    )
}

pub struct WordProjection;

impl WordProjection {
    pub fn select(selection_sql: &str, selection: MeaningSelection) -> String {
        let source = format!(
            r#"(
    SELECT e.*, row_number() OVER () AS selection_order
    FROM ({selection_sql}) AS e
) AS w"#
        );
        Self::project(&source, "w.selection_order", selection)
    }

    pub fn ranked(count: usize) -> String {
        let values = (0..count)
            .map(|position| format!("(CAST(? AS UINTEGER), {position})"))
            .collect::<Vec<_>>()
            .join(", ");
        let source = format!(
            "lexical_entries AS w JOIN (VALUES {values}) AS ranked(id, position) ON ranked.id = w.id"
        );
        Self::project(&source, "ranked.position", MeaningSelection::All)
    }

    fn project(source: &str, order: &str, selection: MeaningSelection) -> String {
        let meaning = match selection {
            MeaningSelection::All => "s.english",
            MeaningSelection::First => "s.first_english",
        };
        format!(
            r#"
SELECT
    w.id,
    w.simplified,
    w.traditional,
    w.pinyin,
    w.pinyin_numeric,
    w.kind,
    p.hsk2_level,
    p.hsk3_level,
    w.frequency_rank AS frequency,
    {meaning} AS english,
    s.part_of_speech
FROM {source}
JOIN lexical_entry_proficiency_projection AS p ON p.id = w.id
JOIN word_summaries AS s ON s.word_id = w.id
ORDER BY {order}
"#
        )
    }
}
