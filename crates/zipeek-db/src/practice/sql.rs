pub const CATEGORY_CATALOGUE: &str = r#"
SELECT
    c.slug,
    c.label,
    p.label AS parent_label
FROM categories AS c
LEFT JOIN categories AS p
    ON p.id = c.parent_id
WHERE c.status = 'active' AND EXISTS (
    SELECT 1
    FROM category_ancestry AS a
    JOIN categories AS leaf
        ON leaf.slug = a.descendant_slug
    JOIN lexical_sense_categories AS sc
        ON sc.category_id = leaf.id
    WHERE a.ancestor_slug = c.slug
)
ORDER BY coalesce(p.label, c.label), c.label, c.slug
LIMIT 4097
"#;

pub const SEEDED_SAMPLE_ORDER: &str = "hash(concat(CAST(? AS VARCHAR), ':', CAST(w.id AS VARCHAR)))";

pub const SAMPLE_WRITTEN_ELIGIBILITY: &str = "trim(w.simplified) <> '' AND trim(w.pinyin) <> ''";
