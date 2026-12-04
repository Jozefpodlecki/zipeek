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
        match self {
            Self::All => format!(
                r#"(
    SELECT string_agg(d.definition, '|' ORDER BY d.sense_order)
    FROM ({SENSE_TEXT}) AS d
    WHERE d.entry_id = w.id
)"#
            ),
            Self::First => format!(
                r#"(
    SELECT d.definition
    FROM ({SENSE_TEXT}) AS d
    WHERE d.entry_id = w.id
      AND d.definition IS NOT NULL
    ORDER BY d.sense_order
    LIMIT 1
)"#
            ),
        }
    }
}

pub struct WordProjection;

impl WordProjection {
    pub fn select(selection_sql: &str, selection: MeaningSelection) -> String {
        let meaning = selection.expression();
        format!(
            r#"
SELECT
    w.id,
    w.simplified,
    w.traditional,
    w.pinyin,
    w.pinyin_numeric,
    w.kind,
    w.hsk2_level,
    w.hsk3_level,
    w.frequency_rank AS frequency,
    {meaning} AS english,
    (
        SELECT string_agg(DISTINCT p.code, ',' ORDER BY p.code)
        FROM lexical_senses AS s
        JOIN lexical_sense_pos AS p ON p.sense_id = s.id
        WHERE s.entry_id = w.id
    ) AS part_of_speech
FROM (
    SELECT e.*, row_number() OVER () AS selection_order
    FROM ({selection_sql}) AS e
) AS w
ORDER BY w.selection_order
"#
        )
    }
}
