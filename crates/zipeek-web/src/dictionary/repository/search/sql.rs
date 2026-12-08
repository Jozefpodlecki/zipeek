pub const ENGLISH_FULL_TEXT: &str = r#"
SELECT w.*
FROM (
    SELECT
        word_id AS id,
        CASE WHEN word_id IN (SELECT word_id FROM lexical_search_updates)
            THEN CASE WHEN list_has_any(regexp_split_to_array(lower(english_text), '[^a-z0-9]+'), regexp_split_to_array(lower(query.text), '[^a-z0-9]+')) THEN 1.0 ELSE NULL END
            ELSE fts_main_word_search_documents.match_bm25(word_id, query.text)
        END AS score
    FROM word_search_documents
    CROSS JOIN (SELECT ? AS text) AS query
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
        CASE WHEN word_id IN (SELECT word_id FROM lexical_search_updates)
            THEN CASE WHEN list_has_any(regexp_split_to_array(lower(english_text), '[^a-z0-9]+'), regexp_split_to_array(lower(query.text), '[^a-z0-9]+')) THEN 1.0 ELSE NULL END
            ELSE fts_main_word_search_documents.match_bm25(word_id, query.text)
        END AS score
    FROM word_search_documents
    CROSS JOIN (SELECT ? AS text) AS query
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

pub const FILTER_METADATA: &str = r#"
WITH RECURSIVE paths AS (
    SELECT id, slug, label, label AS path, status
    FROM categories
    WHERE parent_id IS NULL
    UNION ALL
    SELECT c.id, c.slug, c.label, p.path || ' / ' || c.label, c.status
    FROM categories AS c
    JOIN paths AS p ON p.id = c.parent_id
)
SELECT 'part_of_speech' AS kind, code AS value, label
FROM parts_of_speech
UNION ALL
SELECT 'category', slug, path
FROM paths
WHERE status = 'active'
UNION ALL
SELECT DISTINCT 'expression_subtype', expression_subtype,
    CASE expression_subtype
        WHEN 'chengyu' THEN 'Classical idioms (成语)'
        WHEN 'yanyu' THEN 'Proverbs (谚语)'
        WHEN 'xiehouyu' THEN 'Two-part allegorical sayings (歇后语)'
        WHEN 'guanyongyu' THEN 'Colloquial idiomatic expressions (惯用语)'
        WHEN 'suyu' THEN 'Common sayings (俗语)'
        ELSE replace(expression_subtype, '_', ' ')
    END
FROM lexical_entries
WHERE expression_subtype IS NOT NULL AND trim(expression_subtype) <> ''
ORDER BY kind, label, value
"#;

pub const DEFAULT_HEADWORD_RANK: &str = r#"
CASE
    WHEN regexp_full_match(w.simplified, '[0-9]+') THEN 3
    WHEN regexp_matches(w.simplified, '^[0-9]') THEN 2
    WHEN regexp_matches(w.simplified, '[A-Za-z0-9]') THEN 1
    ELSE 0
END
"#;

pub const PRONUNCIATION_ELIGIBLE: &str = r#"
w.kind <> 'symbol'
AND trim(w.pinyin) <> ''
AND NOT regexp_full_match(w.simplified, '[0-9０-９]+')
"#;

pub const NOT_CLASSIFIER_ONLY: &str = r#"
(
    NOT EXISTS (
        SELECT 1 FROM lexical_senses AS s
        JOIN lexical_sense_pos AS p ON p.sense_id = s.id
        WHERE s.entry_id = w.id AND p.code = 'classifier'
    )
    OR EXISTS (
        SELECT 1 FROM lexical_senses AS s
        JOIN lexical_sense_pos AS p ON p.sense_id = s.id
        WHERE s.entry_id = w.id AND p.code <> 'classifier'
    )
)
"#;
