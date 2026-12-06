pub const ENTRY_EXAMPLES: &str = r#"
SELECT e.id AS sentence_id, e.chinese, e.traditional, e.english, e.pinyin,
       string_agg(CAST(s.sense_order AS VARCHAR), ', ' ORDER BY s.sense_order) AS sense_context
FROM entry_example_sentences a
JOIN example_sentences e ON e.id = a.sentence_id
LEFT JOIN lexical_senses s ON s.id = a.sense_id AND s.entry_id = a.entry_id
WHERE a.entry_id = ? AND e.review_status = 'reviewed'
GROUP BY e.id, e.chinese, e.traditional, e.english, e.pinyin
ORDER BY min(a.display_order), e.id
LIMIT 3
"#;
