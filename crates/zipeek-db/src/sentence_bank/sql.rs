pub(super) const SENTENCES: &str = r#"
SELECT s.id, CAST(s.revision AS VARCHAR) AS revision, s.origin, s.hanzi, s.normalized_hanzi, s.intended_meaning,
       CAST(a.sentence_revision AS VARCHAR) AS analysis_revision,
       CAST(a.schema_version AS VARCHAR) AS schema_version,
       a.acceptability, a.explanation, a.pinyin, a.translation, a.difficulty,
       CAST(a.estimated_hsk AS VARCHAR) AS estimated_hsk, a.rationale,
       a.alternatives_json, a.features_json, a.nuance_json, a.notes_json,
       COALESCE((SELECT to_json(list(struct_pack(hanzi := v.hanzi, pinyin := v.pinyin,
                       meaning := v.meaning) ORDER BY v.position))::VARCHAR
                 FROM sentence_vocabulary v WHERE v.sentence_id = s.id), '[]') AS vocabulary_json,
       COALESCE((SELECT to_json(list(struct_pack(pattern := g.pattern, explanation := g.explanation,
                       example_fragment := g.example_fragment) ORDER BY g.position))::VARCHAR
                 FROM sentence_grammar g WHERE g.sentence_id = s.id), '[]') AS grammar_json
FROM sentences s LEFT JOIN sentence_analyses a ON a.sentence_id = s.id
"#;
pub(super) const SETS: &str = r#"
SELECT t.id, CAST(t.revision AS VARCHAR) AS revision, t.name,
       COALESCE((SELECT to_json(list(m.sentence_id ORDER BY m.position))::VARCHAR
                 FROM sentence_set_members m WHERE m.set_id = t.id), '[]') AS members_json,
       EXISTS (SELECT 1 FROM sentence_set_members m LEFT JOIN sentences s ON s.id = m.sentence_id
               WHERE m.set_id = t.id AND s.id IS NULL) AS orphaned
FROM sentence_sets t
"#;

pub(super) const SENTENCE_AVAILABLE: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentences
WHERE id = ? OR normalized_hanzi = ?) AS ok
"#;

pub(super) const INSERT_SENTENCE: &str = r#"
INSERT INTO sentences (id, revision, hanzi, normalized_hanzi, intended_meaning, origin)
VALUES (?, CAST(? AS UBIGINT), ?, ?, ?, ?)
"#;

pub(super) const SET_HAS_CAPACITY: &str = r#"
SELECT (SELECT count(*) FROM sentence_set_members
WHERE set_id = ?) < ? AS ok
"#;

pub(super) const MEMBERSHIP_AVAILABLE: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_set_members
WHERE set_id = ? AND sentence_id = ?) AS ok
"#;

pub(super) const APPEND_MEMBER: &str = r#"
INSERT INTO sentence_set_members (set_id, sentence_id, position)
SELECT ?, ?, coalesce(max(position), -1) + 1 FROM sentence_set_members
WHERE set_id = ?
"#;

pub(super) const ADVANCE_SET_REVISION: &str = r#"
UPDATE sentence_sets
SET revision = CAST(? AS UBIGINT), updated_at = current_timestamp
WHERE id = ?
"#;

pub(super) const MEMBERSHIP_AT_REVISION: &str = r#"
SELECT EXISTS (SELECT 1 FROM sentence_set_members m
JOIN sentence_sets t ON t.id = m.set_id
WHERE m.set_id = ? AND m.sentence_id = ? AND t.revision = CAST(? AS UBIGINT)) AS ok
"#;

pub(super) const SENTENCE_ORIGIN_MATCHES: &str = r#"
SELECT EXISTS (SELECT 1 FROM sentences
WHERE id = ? AND origin = ?) AS ok
"#;

pub(super) const SENTENCE_TEXT_AVAILABLE: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentences
WHERE normalized_hanzi = ?
  AND id <> ?) AS ok
"#;

pub(super) const UPDATE_SENTENCE: &str = r#"
UPDATE sentences
SET revision = CAST(? AS UBIGINT), hanzi = ?, normalized_hanzi = ?, intended_meaning = ?, updated_at = current_timestamp
WHERE id = ?
"#;

pub(super) const BANK_HAS_SET_CAPACITY: &str = r#"
SELECT (SELECT count(*) FROM sentence_sets) < ? AS ok
"#;

pub(super) const SET_AVAILABLE: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_sets
WHERE id = ? OR name = ?) AS ok
"#;

pub(super) const INSERT_SET: &str = r#"
INSERT INTO sentence_sets (id, revision, name)
VALUES (?, CAST(? AS UBIGINT), ?)
"#;

pub(super) const SET_NAME_AVAILABLE: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_sets
WHERE name = ?
  AND id <> ?) AS ok
"#;

pub(super) const UPDATE_SET: &str = r#"
UPDATE sentence_sets
SET revision = CAST(? AS UBIGINT), name = ?, updated_at = current_timestamp
WHERE id = ?
"#;

pub(super) const DELETE_SET_MEMBERS: &str = r#"
DELETE FROM sentence_set_members
WHERE set_id = ?
"#;

pub(super) const ADVANCE_CONTAINING_SETS: &str = r#"
UPDATE sentence_sets
SET revision = revision + 1, updated_at = current_timestamp
WHERE id IN (SELECT set_id FROM sentence_set_members
WHERE sentence_id = ?)
"#;

pub(super) const DELETE_SENTENCE_MEMBERS: &str = r#"
DELETE FROM sentence_set_members
WHERE sentence_id = ?
"#;

pub(super) const DELETE_SENTENCE: &str = r#"
DELETE FROM sentences
WHERE id = ?
"#;

pub(super) const NO_SENTENCE_MEMBERS: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_set_members
WHERE sentence_id = ?) AS ok
"#;

pub(super) const NO_SENTENCE_ANALYSIS: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_analyses
WHERE sentence_id = ?) AS ok
"#;

pub(super) const NO_SENTENCE_VOCABULARY: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_vocabulary
WHERE sentence_id = ?) AS ok
"#;

pub(super) const NO_SENTENCE_GRAMMAR: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_grammar
WHERE sentence_id = ?) AS ok
"#;

pub(super) const DELETE_SET: &str = r#"
DELETE FROM sentence_sets
WHERE id = ?
"#;

pub(super) const NO_SET_MEMBERS: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_set_members
WHERE set_id = ?) AS ok
"#;

pub(super) const SENTENCE_AT_REVISION: &str = r#"
SELECT EXISTS (SELECT 1 FROM sentences
WHERE id = ?
  AND revision = CAST(? AS UBIGINT)) AS ok
"#;

pub(super) const SET_AT_REVISION: &str = r#"
SELECT EXISTS (SELECT 1 FROM sentence_sets
WHERE id = ?
  AND revision = CAST(? AS UBIGINT)) AS ok
"#;

pub(super) const INSERT_MEMBERS_PREFIX: &str =
    "INSERT INTO sentence_set_members (set_id, sentence_id, position) VALUES ";

pub(super) const DELETE_VOCABULARY: &str = r#"
DELETE FROM sentence_vocabulary
WHERE sentence_id = ?
"#;

pub(super) const DELETE_GRAMMAR: &str = r#"
DELETE FROM sentence_grammar
WHERE sentence_id = ?
"#;

pub(super) const DELETE_ANALYSIS: &str = r#"
DELETE FROM sentence_analyses
WHERE sentence_id = ?
"#;

pub(super) const INSERT_ANALYSIS: &str = r#"
INSERT INTO sentence_analyses (
    sentence_id, sentence_revision, schema_version, acceptability, explanation,
    pinyin, translation, difficulty, estimated_hsk, rationale, alternatives_json,
    features_json, nuance_json, notes_json
)
VALUES (?, CAST(? AS UBIGINT), 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
"#;

pub(super) const INSERT_VOCABULARY_PREFIX: &str =
    "INSERT INTO sentence_vocabulary (sentence_id, position, hanzi, pinyin, meaning) VALUES ";

pub(super) const INSERT_GRAMMAR_PREFIX: &str = "INSERT INTO sentence_grammar (sentence_id, position, pattern, explanation, example_fragment) VALUES ";
