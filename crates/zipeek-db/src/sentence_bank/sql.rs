pub(super) const SENTENCES: &str = r#"
SELECT
    CAST(s.id AS VARCHAR) AS id,
    s.language_code,
    CAST(s.revision AS VARCHAR) AS revision,
    s.origin,
    s.intended_meaning,
    COALESCE(
        (
            SELECT to_json(
                list(
                    struct_pack(
                        position := f.position,
                        language_code := f.language_code,
                        orthography_code := f.orthography_code,
                        text := f.text,
                        normalized_text := f.normalized_text
                    )
                    ORDER BY f.position
                )
            )::VARCHAR
            FROM sentence_forms f
            WHERE f.sentence_id = s.id
        ),
        '[]'
    ) AS forms_json,
    CASE WHEN a.sentence_id IS NULL THEN NULL ELSE to_json(
        struct_pack(
            sentence_revision := CAST(a.sentence_revision AS VARCHAR),
            acceptability := a.acceptability,
            explanation := struct_pack(
                language_code := a.explanation_language_code,
                text := a.explanation
            ),
            methodology := a.methodology,
            provenance := CASE WHEN a.provider IS NULL THEN NULL ELSE struct_pack(
                provider := a.provider,
                model := a.model
            ) END,
            analysis := struct_pack(
                pronunciations := COALESCE(
                    (
                        SELECT list(
                            struct_pack(
                                form_position := p.form_position,
                                transcription := struct_pack(
                                    notation_code := p.notation_code,
                                    variety_code := p.variety_code,
                                    text := p.transcription
                                )
                            )
                            ORDER BY p.position
                        )
                        FROM sentence_pronunciations p
                        WHERE p.sentence_id = s.id
                    ),
                    []
                ),
                translations := COALESCE(
                    (
                        SELECT list(
                            struct_pack(
                                language_code := t.language_code,
                                kind := t.kind,
                                text := t.text
                            )
                            ORDER BY t.position
                        )
                        FROM sentence_translations t
                        WHERE t.sentence_id = s.id
                    ),
                    []
                ),
                proficiency := COALESCE(
                    (
                        SELECT list(
                            struct_pack(
                                framework_code := p.framework_code,
                                level_code := p.level_code
                            )
                            ORDER BY p.position
                        )
                        FROM sentence_proficiency p
                        WHERE p.sentence_id = s.id
                    ),
                    []
                ),
                vocabulary := COALESCE(
                    (
                        SELECT list(
                            struct_pack(
                                form_position := v.form_position,
                                surface_text := v.surface_text,
                                span := struct_pack(
                                    start := v.start_offset,
                                    "end" := v.end_offset
                                ),
                                meaning := CASE WHEN v.meaning IS NULL THEN NULL ELSE struct_pack(
                                    language_code := v.meaning_language_code,
                                    text := v.meaning
                                ) END,
                                pronunciation := CASE WHEN v.transcription IS NULL THEN NULL ELSE struct_pack(
                                    notation_code := v.notation_code,
                                    variety_code := v.variety_code,
                                    text := v.transcription
                                ) END,
                                lexical_reference := CASE WHEN v.lexical_entry_id IS NULL THEN NULL ELSE struct_pack(
                                    target := struct_pack(
                                        entry_id := v.lexical_entry_id,
                                        sense_id := v.sense_id
                                    ),
                                    dictionary_sha256 := v.dictionary_sha256
                                ) END
                            )
                            ORDER BY v.position
                        )
                        FROM sentence_vocabulary v
                        WHERE v.sentence_id = s.id
                    ),
                    []
                ),
                grammar := COALESCE(
                    (
                        SELECT list(
                            struct_pack(
                                form_position := g.form_position,
                                pattern := g.pattern,
                                explanation := struct_pack(
                                    language_code := g.explanation_language_code,
                                    text := g.explanation
                                ),
                                example_fragment := g.example_fragment,
                                span := struct_pack(
                                    start := g.start_offset,
                                    "end" := g.end_offset
                                )
                            )
                            ORDER BY g.position
                        )
                        FROM sentence_grammar g
                        WHERE g.sentence_id = s.id
                    ),
                    []
                ),
                alternatives := COALESCE(
                    (
                        SELECT list(
                            n.text
                            ORDER BY n.position
                        )
                        FROM sentence_annotations n
                        WHERE n.sentence_id = s.id AND n.kind = 'alternative'
                    ),
                    []
                ),
                features := COALESCE(
                    (
                        SELECT list(
                            n.text
                            ORDER BY n.position
                        )
                        FROM sentence_annotations n
                        WHERE n.sentence_id = s.id AND n.kind = 'feature'
                    ),
                    []
                ),
                nuance := COALESCE(
                    (
                        SELECT list(
                            n.text
                            ORDER BY n.position
                        )
                        FROM sentence_annotations n
                        WHERE n.sentence_id = s.id AND n.kind = 'nuance'
                    ),
                    []
                ),
                notes := COALESCE(
                    (
                        SELECT list(
                            n.text
                            ORDER BY n.position
                        )
                        FROM sentence_annotations n
                        WHERE n.sentence_id = s.id AND n.kind = 'note'
                    ),
                    []
                ),
                rationale := a.rationale
            )
        )
    )::VARCHAR END AS assessment_json,
    ((
        SELECT count(*) <> COALESCE(
            max(p.position),
            -1
        ) + 1
        FROM sentence_pronunciations p
        WHERE p.sentence_id = s.id
    ) OR (
        SELECT count(*) <> COALESCE(
            max(t.position),
            -1
        ) + 1
        FROM sentence_translations t
        WHERE t.sentence_id = s.id
    ) OR (
        SELECT count(*) <> COALESCE(
            max(p.position),
            -1
        ) + 1
        FROM sentence_proficiency p
        WHERE p.sentence_id = s.id
    ) OR (
        SELECT count(*) <> COALESCE(
            max(v.position),
            -1
        ) + 1
        FROM sentence_vocabulary v
        WHERE v.sentence_id = s.id
    ) OR (
        SELECT count(*) <> COALESCE(
            max(g.position),
            -1
        ) + 1
        FROM sentence_grammar g
        WHERE g.sentence_id = s.id
    ) OR EXISTS (
        SELECT 1
        FROM sentence_annotations n
        WHERE n.sentence_id = s.id
        GROUP BY kind
        HAVING count(*) <> max(position) + 1
    )) AS invalid_assessment_order,
    (EXISTS (
        SELECT 1
        FROM sentence_pronunciations p
        WHERE p.sentence_id = s.id
    ) OR EXISTS (
        SELECT 1
        FROM sentence_translations t
        WHERE t.sentence_id = s.id
    ) OR EXISTS (
        SELECT 1
        FROM sentence_proficiency p
        WHERE p.sentence_id = s.id
    ) OR EXISTS (
        SELECT 1
        FROM sentence_vocabulary v
        WHERE v.sentence_id = s.id
    ) OR EXISTS (
        SELECT 1
        FROM sentence_grammar g
        WHERE g.sentence_id = s.id
    ) OR EXISTS (
        SELECT 1
        FROM sentence_annotations n
        WHERE n.sentence_id = s.id
    )) AS has_assessment_rows
FROM sentences s
LEFT JOIN sentence_analyses a
    ON a.sentence_id = s.id
"#;
pub(super) const SETS: &str = r#"
SELECT
    CAST(t.id AS VARCHAR) AS id,
    CAST(t.revision AS VARCHAR) AS revision,
    t.name,
    COALESCE(
        (
            SELECT to_json(
                list(
                    CAST(m.sentence_id AS VARCHAR)
                    ORDER BY m.position
                )
            )::VARCHAR
            FROM sentence_set_members m
            WHERE m.set_id = t.id
        ),
        '[]'
    ) AS members_json,
    EXISTS (
        SELECT 1
        FROM sentence_set_members m
        LEFT JOIN sentences s
            ON s.id = m.sentence_id
        WHERE m.set_id = t.id AND s.id IS NULL
    ) AS orphaned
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

pub(super) const INSERT_ANALYSIS: &str = "INSERT INTO sentence_analyses (sentence_id, sentence_revision, acceptability, explanation, explanation_language_code, methodology, provider, model, rationale) VALUES (CAST(? AS BIGINT), CAST(? AS UBIGINT), ?, ?, ?, ?, ?, ?, ?)";
pub(super) const INSERT_PRONUNCIATIONS_PREFIX: &str = "INSERT INTO sentence_pronunciations (sentence_id, position, form_position, notation_code, variety_code, transcription) VALUES ";
pub(super) const INSERT_TRANSLATIONS_PREFIX: &str = "INSERT INTO sentence_translations (sentence_id, position, language_code, kind, text) VALUES ";
pub(super) const INSERT_PROFICIENCY_PREFIX: &str = "INSERT INTO sentence_proficiency (sentence_id, position, framework_code, level_code) VALUES ";
pub(super) const INSERT_VOCABULARY_PREFIX: &str = "INSERT INTO sentence_vocabulary (sentence_id, position, form_position, start_offset, end_offset, surface_text, transcription, notation_code, variety_code, meaning, meaning_language_code, lexical_entry_id, sense_id, dictionary_sha256) VALUES ";
pub(super) const INSERT_GRAMMAR_PREFIX: &str = "INSERT INTO sentence_grammar (sentence_id, position, form_position, start_offset, end_offset, pattern, explanation, explanation_language_code, example_fragment) VALUES ";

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
