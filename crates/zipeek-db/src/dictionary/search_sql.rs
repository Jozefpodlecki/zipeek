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

pub const WRITTEN_MATCHES: &str = r#"
SELECT k.word_id AS id,
    min(CASE
        WHEN k.simplified = q.text OR k.traditional = q.text THEN
            CASE WHEN k.form_order = 0 THEN 0 ELSE 1 END
        WHEN starts_with(k.simplified, q.text) OR starts_with(k.traditional, q.text) THEN 2
        ELSE 3
    END) AS written_rank
FROM word_search_keys AS k
CROSS JOIN (VALUES (CAST(? AS VARCHAR))) AS q(text)
WHERE contains(k.simplified, q.text) OR contains(k.traditional, q.text)
GROUP BY k.word_id
"#;

pub fn written_join() -> String {
    format!("JOIN ({WRITTEN_MATCHES}) AS relevance ON relevance.id = w.id")
}

pub const PINYIN_MATCHES: &str = r#"
SELECT id, min(pronunciation_rank) AS pronunciation_rank
FROM (
    SELECT k.word_id AS id,
        CASE
            WHEN (q.plain <> '' AND k.pinyin_plain = q.plain)
                OR (q.sequence <> '' AND regexp_matches(k.pinyin_sequence, '^' || q.sequence || '$')) THEN 0
            WHEN (q.plain <> '' AND starts_with(k.pinyin_plain, q.plain))
                OR (q.sequence <> '' AND regexp_matches(k.pinyin_sequence, '^' || q.sequence || ' ')) THEN 1
            WHEN (q.plain <> '' AND contains(k.pinyin_plain, q.plain))
                OR (q.sequence <> '' AND regexp_matches(k.pinyin_sequence, '(^| )' || q.sequence || '( |$)')) THEN 2
            WHEN q.completion <> '' AND regexp_matches(k.pinyin_sequence, '(^| )' || q.completion || '( |$)') THEN 3
        END AS pronunciation_rank
    FROM word_search_keys AS k
    CROSS JOIN (VALUES (CAST(? AS VARCHAR), CAST(? AS VARCHAR), CAST(? AS VARCHAR))) AS q(plain, sequence, completion)
) AS matches
WHERE pronunciation_rank IS NOT NULL
GROUP BY id
"#;

pub fn pinyin_join() -> String {
    format!("JOIN ({PINYIN_MATCHES}) AS relevance ON relevance.id = w.id")
}

pub const ENGLISH_GLOSS_MATCHES: &str = r#"
SELECT g.word_id AS id,
    min(CASE
        WHEN trim(g.normalized_gloss) = q.text THEN 0
        WHEN starts_with(trim(g.normalized_gloss), q.text) THEN 1
        ELSE 2
    END) AS meaning_rank
FROM word_english_glosses AS g
CROSS JOIN (VALUES (lower(CAST(? AS VARCHAR)))) AS q(text)
WHERE contains(g.normalized_gloss, q.text)
GROUP BY g.word_id
"#;

pub fn candidate_join(include_glosses: bool, include_written_forms: bool) -> String {
    let mut branches = vec![format!(
        "SELECT id, score, NULL::INTEGER AS written_rank, NULL::INTEGER AS pronunciation_rank, NULL::INTEGER AS meaning_rank FROM ({ENGLISH_RELEVANCE}) AS fts_matches"
    )];
    if include_glosses {
        branches.push(format!(
            "SELECT id, NULL::DOUBLE AS score, NULL::INTEGER AS written_rank, NULL::INTEGER AS pronunciation_rank, meaning_rank FROM ({ENGLISH_GLOSS_MATCHES}) AS gloss_matches"
        ));
    }
    if include_written_forms {
        branches.push(format!(
            "SELECT id, NULL::DOUBLE AS score, written_rank, NULL::INTEGER AS pronunciation_rank, NULL::INTEGER AS meaning_rank FROM ({WRITTEN_MATCHES}) AS written_matches"
        ));
        branches.push(format!(
            "SELECT id, NULL::DOUBLE AS score, NULL::INTEGER AS written_rank, pronunciation_rank, NULL::INTEGER AS meaning_rank FROM ({PINYIN_MATCHES}) AS pinyin_matches"
        ));
    }
    let candidates = branches.join("\nUNION ALL\n");
    format!(
        r#"
JOIN (
    SELECT id, max(score) AS score, min(written_rank) AS written_rank,
           min(pronunciation_rank) AS pronunciation_rank, min(meaning_rank) AS meaning_rank
    FROM ({candidates}) AS candidates
    GROUP BY id
) AS relevance ON relevance.id = w.id
"#
    )
}

pub const UNIFIED_RANK: &str = r#"
CASE
    WHEN relevance.written_rank IN (0, 1) THEN relevance.written_rank
    WHEN relevance.pronunciation_rank IS NOT NULL THEN 2 + relevance.pronunciation_rank
    WHEN relevance.written_rank IS NOT NULL THEN 4 + relevance.written_rank
    WHEN relevance.meaning_rank IS NOT NULL THEN 8 + relevance.meaning_rank
    ELSE 11
END
"#;

pub const UNIFIED_SEMANTIC_SCORE: &str = r#"
CASE WHEN relevance.written_rank IS NULL AND relevance.pronunciation_rank IS NULL THEN relevance.score END DESC NULLS LAST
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

#[cfg(all(test, feature = "native", not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::native::{GeneratorDatabase, QueryParameters};
    use serde::Deserialize;
    use std::error::Error;
    use zipeek_core::PinyinSearch;

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct MatchRow {
        id: i32,
        pronunciation_rank: i32,
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Identity {
        id: i32,
    }

    #[test]
    fn pronunciation_candidates_keep_sequence_tones_best_form_and_global_rank()
    -> Result<(), Box<dyn Error>> {
        let database = GeneratorDatabase::open()?;
        let session = database.session();
        session.execute_batch("search fixture", r#"
CREATE TABLE word_search_keys (word_id INTEGER, form_order INTEGER, simplified VARCHAR, traditional VARCHAR, pinyin_plain VARCHAR, pinyin_sequence VARCHAR);
INSERT INTO word_search_keys VALUES
    (1, 0, '表', '表', 'biao', 'biao3'),
    (2, 0, '哥', '哥', 'ge', 'ge1'),
    (3, 0, '表格', '表格', 'biaoge', 'biao3 ge2'),
    (4, 0, '表格化', '表格化', 'biaogehua', 'biao3 ge2 hua4'),
    (5, 0, '小表哥', '小表哥', 'xiaobiaoge', 'xiao3 biao3 ge1'),
    (6, 0, '表更', '表更', 'biaogeng', 'biao3 geng1'),
    (7, 0, '哥表', '哥表', 'gebiao', 'ge1 biao3'),
    (8, 0, '表型哥', '表型哥', 'biaoxingge', 'biao3 xing2 ge1'),
    (9, 0, '表哥', '表哥', 'biaoge', 'biao3 ge1'),
    (9, 1, '表哥', '表哥', 'biaoge', 'biao3 ge1'),
    (10, 0, '異形', '異形', 'yixing', 'yi4 xing2'),
    (10, 1, '表哥', '表哥', 'biaoge', 'biao3 ge1'),
    (11, 0, '先', '先', 'xian', 'xian1'),
    (12, 0, '西安', '西安', 'xian', 'xi1 an1'),
    (13, 0, '吗', '嗎', 'ma', 'ma5'),
    (14, 0, '妈', '媽', 'ma', 'ma1'),
    (15, 0, '女', '女', 'nv', 'nv3'),
    (16, 0, '表哥', '表哥', 'biaoge', 'biao ge');
CREATE TABLE lexical_entries (id INTEGER, frequency_rank INTEGER);
INSERT INTO lexical_entries SELECT id, CASE id WHEN 3 THEN 1 WHEN 9 THEN 2 ELSE id + 10 END FROM range(1, 17) AS r(id);
CREATE TABLE word_english_glosses (word_id INTEGER, normalized_gloss VARCHAR);
INSERT INTO word_english_glosses VALUES (1, 'biao ge'), (9, 'older male cousin');
CREATE TABLE word_search_documents (word_id INTEGER, english_text VARCHAR);
INSERT INTO word_search_documents VALUES (1, 'biao ge'), (9, 'older male cousin');
CREATE TABLE lexical_search_updates (word_id INTEGER);
CREATE SCHEMA fts_main_word_search_documents;
CREATE MACRO fts_main_word_search_documents.match_bm25(document_id, query_text) AS
    CASE WHEN document_id = 1 AND length(query_text) > 0 THEN 1000.0::DOUBLE ELSE NULL::DOUBLE END;
"#)?;
        let statement = format!("SELECT id, pronunciation_rank FROM ({PINYIN_MATCHES}) AS matches ORDER BY pronunciation_rank, id");
        for (text, expected) in [
            ("biao ge", vec![(3, 0), (9, 0), (10, 0), (16, 0), (4, 1), (5, 2), (6, 3)]),
            ("biaoge", vec![(3, 0), (9, 0), (10, 0), (16, 0), (4, 1), (6, 1), (5, 2)]),
            ("biǎo gē", vec![(9, 0), (10, 0), (5, 2)]),
            ("biao3ge1", vec![(9, 0), (10, 0), (5, 2)]),
            ("biao3 ge2", vec![(3, 0), (4, 1)]),
            ("xi an", vec![(12, 0)]),
            ("xi'an", vec![(12, 0)]),
            ("xian", vec![(11, 0), (12, 0)]),
            ("ma0", vec![(13, 0)]),
            ("nü3", vec![(15, 0)]),
            ("biao g", vec![(3, 3), (4, 3), (5, 3), (6, 3), (9, 3), (10, 3), (16, 3)]),
        ] {
            let query = PinyinSearch::parse(text).unwrap();
            let plain = query.compact().unwrap_or_default();
            let sequence = query.sequence_pattern();
            let completion = query.completion_pattern();
            let rows: Vec<MatchRow> = session.read_rows(
                &statement,
                QueryParameters::new(&[&plain, &sequence, &completion]),
                None,
            )?;
            assert_eq!(rows, expected.into_iter().map(|(id, pronunciation_rank)| MatchRow { id, pronunciation_rank }).collect::<Vec<_>>(), "{text}");
        }
        let text = "biao3ge1";
        let query = PinyinSearch::parse(text).unwrap();
        let plain = query.compact().unwrap_or_default();
        let sequence = query.sequence_pattern();
        let completion = query.completion_pattern();
        let join = candidate_join(true, true);
        let page = format!(
            "SELECT w.id FROM lexical_entries AS w {join} ORDER BY {UNIFIED_RANK}, {UNIFIED_SEMANTIC_SCORE}, w.frequency_rank, w.id LIMIT 1 OFFSET ?"
        );
        let count = format!("SELECT count(*) AS id FROM lexical_entries AS w {join}");
        let total: Vec<Identity> = session.read_rows(
            &count,
            QueryParameters::new(&[&text, &text, &text, &text, &plain, &sequence, &completion]),
            Some(1),
        )?;
        assert_eq!(total, vec![Identity { id: 4 }]);
        for (offset, id) in [(0_i32, 9), (1, 10), (2, 5), (3, 1)] {
            let rows: Vec<Identity> = session.read_rows(
                &page,
                QueryParameters::new(&[&text, &text, &text, &text, &plain, &sequence, &completion, &offset]),
                Some(1),
            )?;
            assert_eq!(rows, vec![Identity { id }]);
        }
        Ok(())
    }
}
