pub const CATALOGUE: &str = r#"
WITH notation AS (
    SELECT pattern_id, system_code, text
    FROM grammar_pattern_notations
    QUALIFY row_number() OVER (PARTITION BY pattern_id ORDER BY ordinal, system_code) = 1
), realization AS (
    SELECT pattern_id, template
    FROM grammar_realizations
    QUALIFY row_number() OVER (PARTITION BY pattern_id ORDER BY realization_id) = 1
), functions AS (
    SELECT m.pattern_id,
        string_agg(f.label, ' · ' ORDER BY m.ordinal) AS function_labels,
        first(f.icon_key ORDER BY m.ordinal) AS icon_key
    FROM grammar_pattern_functions m
    JOIN grammar_functions f ON f.code = m.function_code
    GROUP BY m.pattern_id
), example AS (
    SELECT id, pattern_id, example_text
    FROM grammar_teaching
    QUALIFY row_number() OVER (PARTITION BY pattern_id ORDER BY id) = 1
), translation AS (
    SELECT example_id, text
    FROM grammar_example_translations
    QUALIFY row_number() OVER (PARTITION BY example_id ORDER BY ordinal, language_code) = 1
)
SELECT p.id, p.label, p.explanation, p.short_label,
    coalesce(n.text, '') AS notation, n.system_code AS notation_system,
    r.template, coalesce(f.function_labels, '') AS function_labels, f.icon_key,
    e.example_text AS example, tr.text AS translation
FROM grammar_patterns p
LEFT JOIN notation n ON n.pattern_id = p.id
LEFT JOIN realization r ON r.pattern_id = p.id
LEFT JOIN functions f ON f.pattern_id = p.id
LEFT JOIN example e ON e.pattern_id = p.id
LEFT JOIN translation tr ON tr.example_id = e.id
ORDER BY p.id
"#;
