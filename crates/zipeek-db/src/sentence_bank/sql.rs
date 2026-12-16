pub(super) const SENTENCES: &str = r#"
SELECT CAST(s.id AS VARCHAR) AS id, s.language_code, CAST(s.revision AS VARCHAR) AS revision, s.origin, s.intended_meaning,
       COALESCE((SELECT to_json(list(struct_pack(position := form.position, language_code := form.language_code,
           orthography_code := form.orthography_code, text := form.text, normalized_text := form.normalized_text)
           ORDER BY form.position))::VARCHAR FROM sentence_forms form WHERE form.sentence_id = s.id), '[]') AS forms_json,
       CAST(a.sentence_revision AS VARCHAR) AS analysis_revision,
       a.acceptability, a.explanation, pronunciation.transcription AS pinyin, translation.text AS translation,
       proficiency.reported_level AS estimated_hsk, a.rationale,
       (EXISTS (SELECT 1 FROM sentence_pronunciations p WHERE p.sentence_id = s.id)
        OR EXISTS (SELECT 1 FROM sentence_translations t WHERE t.sentence_id = s.id)
        OR EXISTS (SELECT 1 FROM sentence_proficiency p WHERE p.sentence_id = s.id)
        OR EXISTS (SELECT 1 FROM sentence_vocabulary v WHERE v.sentence_id = s.id)
        OR EXISTS (SELECT 1 FROM sentence_grammar g WHERE g.sentence_id = s.id)
        OR EXISTS (SELECT 1 FROM sentence_annotations n WHERE n.sentence_id = s.id)) AS has_assessment_rows,
       (EXISTS (SELECT 1 FROM sentence_vocabulary v WHERE v.sentence_id = s.id AND v.form_position <> 0)
        OR EXISTS (SELECT 1 FROM sentence_grammar g WHERE g.sentence_id = s.id AND g.form_position <> 0)) AS invalid_annotation_form,
       COALESCE((SELECT to_json(list(n.text ORDER BY n.position))::VARCHAR
                 FROM sentence_annotations n WHERE n.sentence_id = s.id AND n.kind = 'alternative'), '[]') AS alternatives_json,
       COALESCE((SELECT to_json(list(n.text ORDER BY n.position))::VARCHAR
                 FROM sentence_annotations n WHERE n.sentence_id = s.id AND n.kind = 'feature'), '[]') AS features_json,
       COALESCE((SELECT to_json(list(n.text ORDER BY n.position))::VARCHAR
                 FROM sentence_annotations n WHERE n.sentence_id = s.id AND n.kind = 'nuance'), '[]') AS nuance_json,
       COALESCE((SELECT to_json(list(n.text ORDER BY n.position))::VARCHAR
                 FROM sentence_annotations n WHERE n.sentence_id = s.id AND n.kind = 'note'), '[]') AS notes_json,
       COALESCE((SELECT to_json(list(struct_pack(hanzi := v.surface_text, pinyin := v.transcription,
                       span := struct_pack(start := v.start_offset, "end" := v.end_offset),
                       meaning := v.meaning) ORDER BY v.position))::VARCHAR
                 FROM sentence_vocabulary v WHERE v.sentence_id = s.id), '[]') AS vocabulary_json,
       COALESCE((SELECT to_json(list(struct_pack(pattern := g.pattern, explanation := g.explanation,
                       span := struct_pack(start := g.start_offset, "end" := g.end_offset),
                       example_fragment := g.example_fragment) ORDER BY g.position))::VARCHAR
                 FROM sentence_grammar g WHERE g.sentence_id = s.id), '[]') AS grammar_json
FROM sentences s LEFT JOIN sentence_forms f ON f.sentence_id = s.id AND f.position = 0
LEFT JOIN sentence_analyses a ON a.sentence_id = s.id
LEFT JOIN sentence_pronunciations pronunciation ON pronunciation.sentence_id = s.id
    AND pronunciation.notation_code = 'pinyin' AND pronunciation.position = 0
LEFT JOIN sentence_translations translation ON translation.sentence_id = s.id
    AND translation.language_code = 'eng' AND translation.kind = 'natural' AND translation.position = 0
LEFT JOIN sentence_proficiency proficiency ON proficiency.sentence_id = s.id
    AND proficiency.framework_code = 'hsk3'
"#;
pub(super) const SETS: &str = r#"
SELECT CAST(t.id AS VARCHAR) AS id, CAST(t.revision AS VARCHAR) AS revision, t.name,
       COALESCE((SELECT to_json(list(CAST(m.sentence_id AS VARCHAR) ORDER BY m.position))::VARCHAR
                 FROM sentence_set_members m WHERE m.set_id = t.id), '[]') AS members_json,
       EXISTS (SELECT 1 FROM sentence_set_members m LEFT JOIN sentences s ON s.id = m.sentence_id
               WHERE m.set_id = t.id AND s.id IS NULL) AS orphaned
FROM sentence_sets t
"#;

pub(super) const SENTENCE_AVAILABLE: &str =
    "SELECT NOT EXISTS (SELECT 1 FROM sentences WHERE id = CAST(? AS BIGINT)) AS ok";

pub(super) const FORM_AVAILABLE: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_forms
WHERE language_code = ? AND orthography_code = ? AND normalized_text = ?
AND sentence_id IS DISTINCT FROM CAST(? AS BIGINT)) AS ok
"#;

pub(super) const INSERT_SENTENCE: &str = r#"
INSERT INTO sentences (id, revision, language_code, intended_meaning, origin)
VALUES (CAST(? AS BIGINT), CAST(? AS UBIGINT), ?, ?, ?)
"#;

pub(super) const SET_HAS_CAPACITY: &str = r#"
SELECT (SELECT count(*) FROM sentence_set_members
WHERE set_id = CAST(? AS BIGINT)) < ? AS ok
"#;

pub(super) const MEMBERSHIP_AVAILABLE: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_set_members
WHERE set_id = CAST(? AS BIGINT) AND sentence_id = CAST(? AS BIGINT)) AS ok
"#;

pub(super) const APPEND_MEMBER: &str = r#"
INSERT INTO sentence_set_members (set_id, sentence_id, position)
SELECT CAST(? AS BIGINT), CAST(? AS BIGINT), coalesce(max(position), -1) + 1 FROM sentence_set_members
WHERE set_id = CAST(? AS BIGINT)
"#;

pub(super) const ADVANCE_SET_REVISION: &str = r#"
UPDATE sentence_sets
SET revision = CAST(? AS UBIGINT), updated_at = current_timestamp
WHERE id = CAST(? AS BIGINT)
"#;

pub(super) const MEMBERSHIP_AT_REVISION: &str = r#"
SELECT EXISTS (SELECT 1 FROM sentence_set_members m
JOIN sentence_sets t ON t.id = m.set_id
WHERE m.set_id = CAST(? AS BIGINT) AND m.sentence_id = CAST(? AS BIGINT) AND t.revision = CAST(? AS UBIGINT)) AS ok
"#;

pub(super) const SENTENCE_ORIGIN_MATCHES: &str = r#"
SELECT EXISTS (SELECT 1 FROM sentences
WHERE id = CAST(? AS BIGINT) AND origin = ?) AS ok
"#;

pub(super) const UPDATE_SENTENCE: &str = r#"
UPDATE sentences
SET revision = CAST(? AS UBIGINT), language_code = ?, intended_meaning = ?, updated_at = current_timestamp
WHERE id = CAST(? AS BIGINT)
"#;

pub(super) const BANK_HAS_SET_CAPACITY: &str = r#"
SELECT (SELECT count(*) FROM sentence_sets) < ? AS ok
"#;

pub(super) const SET_AVAILABLE: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_sets
WHERE id = CAST(? AS BIGINT) OR name = ?) AS ok
"#;

pub(super) const INSERT_SET: &str = r#"
INSERT INTO sentence_sets (id, revision, name)
VALUES (CAST(? AS BIGINT), CAST(? AS UBIGINT), ?)
"#;

pub(super) const SET_NAME_AVAILABLE: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_sets
WHERE name = ?
  AND id <> CAST(? AS BIGINT)) AS ok
"#;

pub(super) const UPDATE_SET: &str = r#"
UPDATE sentence_sets
SET revision = CAST(? AS UBIGINT), name = ?, updated_at = current_timestamp
WHERE id = CAST(? AS BIGINT)
"#;

pub(super) const DELETE_SET_MEMBERS: &str = r#"
DELETE FROM sentence_set_members
WHERE set_id = CAST(? AS BIGINT)
"#;

pub(super) const ADVANCE_CONTAINING_SETS: &str = r#"
UPDATE sentence_sets
SET revision = revision + 1, updated_at = current_timestamp
WHERE id IN (SELECT set_id FROM sentence_set_members
WHERE sentence_id = CAST(? AS BIGINT))
"#;

pub(super) const DELETE_SENTENCE_MEMBERS: &str = r#"
DELETE FROM sentence_set_members
WHERE sentence_id = CAST(? AS BIGINT)
"#;

pub(super) const DELETE_SENTENCE: &str = r#"
DELETE FROM sentences
WHERE id = CAST(? AS BIGINT)
"#;

pub(super) const NO_SENTENCE_MEMBERS: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_set_members
WHERE sentence_id = CAST(? AS BIGINT)) AS ok
"#;

pub(super) const NO_SENTENCE_ANALYSIS: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_analyses
WHERE sentence_id = CAST(? AS BIGINT)) AS ok
"#;

pub(super) const NO_SENTENCE_VOCABULARY: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_vocabulary
WHERE sentence_id = CAST(? AS BIGINT)) AS ok
"#;

pub(super) const NO_SENTENCE_GRAMMAR: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_grammar
WHERE sentence_id = CAST(? AS BIGINT)) AS ok
"#;

pub(super) const DELETE_SET: &str = r#"
DELETE FROM sentence_sets
WHERE id = CAST(? AS BIGINT)
"#;

pub(super) const NO_SET_MEMBERS: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_set_members
WHERE set_id = CAST(? AS BIGINT)) AS ok
"#;

pub(super) const SENTENCE_AT_REVISION: &str = r#"
SELECT EXISTS (SELECT 1 FROM sentences
WHERE id = CAST(? AS BIGINT)
  AND revision = CAST(? AS UBIGINT)) AS ok
"#;

pub(super) const SET_AT_REVISION: &str = r#"
SELECT EXISTS (SELECT 1 FROM sentence_sets
WHERE id = CAST(? AS BIGINT)
  AND revision = CAST(? AS UBIGINT)) AS ok
"#;

pub(super) const INSERT_MEMBERS_PREFIX: &str =
    "INSERT INTO sentence_set_members (set_id, sentence_id, position) VALUES ";

pub(super) const DELETE_VOCABULARY: &str = r#"
DELETE FROM sentence_vocabulary
WHERE sentence_id = CAST(? AS BIGINT)
"#;

pub(super) const DELETE_GRAMMAR: &str = r#"
DELETE FROM sentence_grammar
WHERE sentence_id = CAST(? AS BIGINT)
"#;

pub(super) const DELETE_ANALYSIS: &str = r#"
DELETE FROM sentence_analyses
WHERE sentence_id = CAST(? AS BIGINT)
"#;

pub(super) const INSERT_ANALYSIS: &str = r#"
INSERT INTO sentence_analyses (
    sentence_id, sentence_revision, acceptability, explanation,
    explanation_language_code, rationale
)
VALUES (CAST(? AS BIGINT), CAST(? AS UBIGINT), ?, ?, 'eng', ?)
"#;

pub(super) const INSERT_VOCABULARY_PREFIX: &str = "INSERT INTO sentence_vocabulary (sentence_id, position, form_position, start_offset, end_offset, surface_text, transcription, meaning, notation_code, meaning_language_code) VALUES ";

pub(super) const INSERT_GRAMMAR_PREFIX: &str = "INSERT INTO sentence_grammar (sentence_id, position, form_position, start_offset, end_offset, pattern, explanation, example_fragment) VALUES ";

pub(super) const DELETE_ANNOTATIONS: &str = r#"
DELETE FROM sentence_annotations WHERE sentence_id = CAST(? AS BIGINT)
"#;

pub(super) const NO_SENTENCE_ANNOTATIONS: &str = r#"
SELECT NOT EXISTS (SELECT 1 FROM sentence_annotations WHERE sentence_id = CAST(? AS BIGINT)) AS ok
"#;

pub(super) const INSERT_ANNOTATIONS_PREFIX: &str =
    "INSERT INTO sentence_annotations (sentence_id, kind, position, text) VALUES ";

pub(super) const DELETE_PRONUNCIATIONS: &str =
    "DELETE FROM sentence_pronunciations WHERE sentence_id = CAST(? AS BIGINT)";
pub(super) const NO_SENTENCE_PRONUNCIATIONS: &str = "SELECT NOT EXISTS (SELECT 1 FROM sentence_pronunciations WHERE sentence_id = CAST(? AS BIGINT)) AS ok";
pub(super) const DELETE_TRANSLATIONS: &str =
    "DELETE FROM sentence_translations WHERE sentence_id = CAST(? AS BIGINT)";
pub(super) const NO_SENTENCE_TRANSLATIONS: &str = "SELECT NOT EXISTS (SELECT 1 FROM sentence_translations WHERE sentence_id = CAST(? AS BIGINT)) AS ok";
pub(super) const DELETE_PROFICIENCY: &str =
    "DELETE FROM sentence_proficiency WHERE sentence_id = CAST(? AS BIGINT)";
pub(super) const NO_SENTENCE_PROFICIENCY: &str = "SELECT NOT EXISTS (SELECT 1 FROM sentence_proficiency WHERE sentence_id = CAST(? AS BIGINT)) AS ok";

pub(super) const INSERT_FORMS_PREFIX: &str = "INSERT INTO sentence_forms (sentence_id, position, language_code, orthography_code, text, normalized_text) VALUES ";
pub(super) const DELETE_FORMS: &str =
    "DELETE FROM sentence_forms WHERE sentence_id = CAST(? AS BIGINT)";
pub(super) const NO_SENTENCE_FORMS: &str =
    "SELECT NOT EXISTS (SELECT 1 FROM sentence_forms WHERE sentence_id = CAST(? AS BIGINT)) AS ok";
