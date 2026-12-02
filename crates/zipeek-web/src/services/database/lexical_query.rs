pub(super) const SENSE_TEXT: &str = r#"
SELECT s.entry_id, s.id AS sense_id, s.sense_order,
       coalesce(nullif(string_agg(g.gloss, '; ' ORDER BY g.gloss_order), ''), s.definition, s.definition_zh) AS definition
FROM lexical_senses AS s LEFT JOIN lexical_glosses AS g ON g.sense_id = s.id
GROUP BY s.entry_id, s.id, s.sense_order, s.definition, s.definition_zh
"#;

#[derive(Clone, Copy)]
pub(super) enum MeaningSelection {
    All,
    First,
}

pub(super) fn meaning_expression(selection: MeaningSelection) -> String {
    match selection {
        MeaningSelection::All => format!("(SELECT string_agg(d.definition, '|' ORDER BY d.sense_order) FROM ({SENSE_TEXT}) AS d WHERE d.entry_id = w.id)"),
        MeaningSelection::First => format!("(SELECT d.definition FROM ({SENSE_TEXT}) AS d WHERE d.entry_id = w.id AND d.definition IS NOT NULL ORDER BY d.sense_order LIMIT 1)"),
    }
}

pub(super) fn word_projection(selection_sql: &str, selection: MeaningSelection) -> String {
    let meaning = meaning_expression(selection);
    format!(r#"SELECT w.id, w.simplified, w.traditional, w.pinyin, w.pinyin_numeric,
    w.hsk2_level, w.hsk3_level, w.frequency_rank AS frequency,
    {meaning} AS english,
    (SELECT string_agg(DISTINCT p.code, ',' ORDER BY p.code)
     FROM lexical_senses s JOIN lexical_sense_pos p ON p.sense_id = s.id
     WHERE s.entry_id = w.id) AS part_of_speech
FROM (SELECT e.*, row_number() OVER () AS selection_order FROM ({selection_sql}) AS e) AS w
ORDER BY w.selection_order"#)
}
