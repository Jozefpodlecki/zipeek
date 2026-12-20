pub const GRAMMAR_LINKS: &str = r#"
SELECT s.sense_order, g.pattern_id, p.label, (SELECT min(c.category_id) FROM grammar_pattern_categories c WHERE c.pattern_id = p.id) AS region, g.role, g.note
FROM lexical_senses s
JOIN lexical_grammar_links g ON g.sense_id = s.id
JOIN grammar_patterns p ON p.id = g.pattern_id
WHERE s.entry_id = ?
ORDER BY s.sense_order, g.pattern_id, g.role
"#;

pub const RELATIONS: &str = r#"
WITH directed AS (
    SELECT sense_id, 'outgoing' AS direction, kind AS relation_type,
           target_entry_id, target_sense_id, relation_order
    FROM lexical_relations WHERE entry_id = ?
    UNION ALL
    SELECT target_sense_id, 'incoming', kind, entry_id, sense_id, relation_order
    FROM lexical_relations WHERE target_entry_id = ?
)
SELECT s.sense_order, d.sense_id, d.direction, d.relation_type,
       CAST(d.target_entry_id AS INTEGER) AS target_entry_id,
       d.target_sense_id, t.sense_order AS target_sense_order,
       e.simplified AS target_simplified
FROM directed d
JOIN lexical_entries e ON e.id = d.target_entry_id
LEFT JOIN lexical_senses s ON s.id = d.sense_id
LEFT JOIN lexical_senses t ON t.id = d.target_sense_id
ORDER BY s.sense_order NULLS FIRST, d.direction, d.relation_order, d.target_entry_id
"#;
