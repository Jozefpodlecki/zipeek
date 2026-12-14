pub const ENGLISH_RELEVANCE: &str = r#"
WITH indexed_scores AS MATERIALIZED (
    SELECT
        d.word_id AS id,
        fts_main_word_search_documents.match_bm25(d.word_id, CAST(? AS VARCHAR)) AS score
    FROM word_search_documents AS d
)
SELECT id, score
FROM indexed_scores
WHERE score IS NOT NULL
  AND id NOT IN (SELECT word_id FROM lexical_search_updates)
UNION ALL
SELECT d.word_id AS id, 1.0::DOUBLE AS score
FROM lexical_search_updates AS u
JOIN word_search_documents AS d ON d.word_id = u.word_id
WHERE list_has_any(
    regexp_split_to_array(lower(d.english_text), '[^a-z0-9]+'),
    regexp_split_to_array(lower(CAST(? AS VARCHAR)), '[^a-z0-9]+')
)
"#;

pub fn english_full_text() -> String {
    format!(
        r#"
SELECT w.id
FROM ({ENGLISH_RELEVANCE}) AS matches
JOIN lexical_entries AS w ON w.id = matches.id
ORDER BY matches.score DESC, w.id ASC
LIMIT ?
"#
    )
}

pub const HANZI_IDS: &str = r#"
SELECT k.word_id AS id FROM word_search_keys AS k
WHERE contains(k.simplified, ?) OR contains(k.traditional, ?)
"#;

pub const PINYIN_IDS: &str = r#"
SELECT k.word_id AS id FROM word_search_keys AS k
WHERE (
      (? <> '' AND contains(k.pinyin_plain, ?))
      OR (? <> '' AND contains(k.pinyin_numeric, ?))
  )
"#;

pub const ENGLISH_GLOSS_IDS: &str = r#"
SELECT word_id AS id
FROM word_english_glosses
WHERE contains(normalized_gloss, lower(?))
"#;

pub fn candidate_join(include_glosses: bool, include_written_forms: bool) -> String {
    let mut branches = vec![format!("SELECT id, score FROM ({ENGLISH_RELEVANCE}) AS fts_matches")];
    if include_glosses {
        branches.push(unscored_candidates(ENGLISH_GLOSS_IDS));
    }
    if include_written_forms {
        branches.push(unscored_candidates(HANZI_IDS));
        branches.push(unscored_candidates(PINYIN_IDS));
    }
    let candidates = branches.join("\nUNION ALL\n");
    format!(
        r#"
JOIN (
    SELECT id, max(score) AS score
    FROM ({candidates}) AS candidates
    GROUP BY id
) AS relevance ON relevance.id = w.id
"#
    )
}

fn unscored_candidates(ids: &str) -> String {
    format!("SELECT id, NULL::DOUBLE AS score FROM ({ids}) AS matched_ids")
}

pub const ENGLISH_RANK: &str = r#"
CASE
    WHEN w.id IN (
        SELECT word_id
        FROM word_english_glosses
        WHERE trim(normalized_gloss) = lower(?)
    ) THEN 0
    WHEN w.id IN (
        SELECT word_id
        FROM word_english_glosses
        WHERE starts_with(trim(normalized_gloss), lower(?))
    ) THEN 1
    ELSE 2
END
"#;

pub const HANZI_RANK: &str = r#"
CASE
    WHEN w.simplified = ? OR w.traditional = ? THEN 0
    WHEN w.id IN (
        SELECT k.word_id FROM word_search_keys AS k
        WHERE k.simplified = ? OR k.traditional = ?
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
