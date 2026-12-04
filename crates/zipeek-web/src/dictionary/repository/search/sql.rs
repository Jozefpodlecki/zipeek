pub const ENGLISH_FULL_TEXT: &str = r#"
SELECT w.*
FROM (
    SELECT
        word_id AS id,
        fts_main_word_search_documents.match_bm25(word_id, ?) AS score
    FROM word_search_documents
) AS matches
JOIN lexical_entries AS w ON w.id = matches.id
WHERE matches.score IS NOT NULL
ORDER BY matches.score DESC, w.id ASC
LIMIT ?
"#;

pub const RELEVANCE: &str = r#"
LEFT JOIN (
    SELECT
        word_id AS id,
        fts_main_word_search_documents.match_bm25(word_id, ?) AS score
    FROM word_search_documents
) AS relevance ON relevance.id = w.id
"#;

pub const HANZI: &str = r#"
EXISTS (
    SELECT 1
    FROM word_search_keys AS k
    WHERE k.word_id = w.id
      AND (contains(k.simplified, ?) OR contains(k.traditional, ?))
)
"#;

pub const PINYIN: &str = r#"
EXISTS (
    SELECT 1
    FROM word_search_keys AS k
    WHERE k.word_id = w.id
      AND (
          (? <> '' AND contains(k.pinyin_plain, ?))
          OR (? <> '' AND contains(k.pinyin_numeric, ?))
      )
)
"#;

pub const ENGLISH: &str = r#"
(relevance.score IS NOT NULL OR EXISTS (
    SELECT 1
    FROM lexical_senses AS s
    JOIN lexical_glosses AS g ON g.sense_id = s.id
    WHERE s.entry_id = w.id
      AND contains(lower(g.gloss), lower(?))
))
"#;

pub const HSK: &str = r#"
CASE ?
    WHEN 'hsk2' THEN w.hsk2_level
    WHEN 'hsk3' THEN w.hsk3_level
END = ?
"#;

pub const POS_PREFIX: &str = r#"
EXISTS (
    SELECT 1
    FROM lexical_senses AS s
    JOIN lexical_sense_pos AS m ON m.sense_id = s.id
    WHERE s.entry_id = w.id
      AND m.code IN "#;

pub const CATEGORY_PREFIX: &str = r#"
EXISTS (
    SELECT 1
    FROM lexical_senses AS s
    JOIN lexical_sense_categories AS m ON m.sense_id = s.id
    JOIN categories AS c ON c.id = m.category_id
    WHERE s.entry_id = w.id
      AND c.slug IN (
          SELECT descendant_slug
          FROM category_ancestry
          WHERE ancestor_slug IN "#;

pub const ENGLISH_RANK: &str = r#"
CASE
    WHEN EXISTS (
        SELECT 1
        FROM lexical_senses AS s
        JOIN lexical_glosses AS g ON g.sense_id = s.id
        WHERE s.entry_id = w.id
          AND lower(trim(g.gloss)) = lower(?)
    ) THEN 0
    WHEN EXISTS (
        SELECT 1
        FROM lexical_senses AS s
        JOIN lexical_glosses AS g ON g.sense_id = s.id
        WHERE s.entry_id = w.id
          AND starts_with(lower(trim(g.gloss)), lower(?))
    ) THEN 1
    ELSE 2
END
"#;

pub const HANZI_RANK: &str = r#"
CASE
    WHEN w.simplified = ? OR w.traditional = ? THEN 0
    WHEN EXISTS (
        SELECT 1
        FROM word_search_keys AS k
        WHERE k.word_id = w.id
          AND (k.simplified = ? OR k.traditional = ?)
    ) THEN 1
    ELSE 2
END
"#;
