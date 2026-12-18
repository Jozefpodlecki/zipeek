pub const ENTRY: &str = r#"
SELECT e.id, e.simplified, e.traditional, e.pinyin_numeric AS pinyin,
    e.kind, e.expression_subtype, e.literal_gloss, e.origin, e.story,
    e.review_status,
    coalesce((SELECT list(struct_pack(
        kind := f.kind, simplified := f.simplified, traditional := f.traditional,
        pinyin := f.pinyin,
        sense_ids := coalesce((SELECT list(fs.sense_id ORDER BY fs.sense_id)
            FROM lexical_form_senses fs
            WHERE fs.entry_id = f.entry_id AND fs.form_order = f.form_order), [])
    ) ORDER BY f.form_order) FROM lexical_forms f WHERE f.entry_id = e.id), []) AS forms,
    coalesce((SELECT list(struct_pack(
        id := s.id, definition := s.definition, definition_zh := s.definition_zh,
        usage_note := s.usage_note,
        glosses := coalesce((SELECT list(g.gloss ORDER BY g.gloss_order)
            FROM lexical_glosses g WHERE g.sense_id = s.id), []),
        parts_of_speech := coalesce((SELECT list(p.code ORDER BY p.code)
            FROM lexical_sense_pos p WHERE p.sense_id = s.id), []),
        category_ids := coalesce((SELECT list(c.category_id ORDER BY c.category_id)
            FROM lexical_sense_categories c WHERE c.sense_id = s.id), []),
        qualifiers := coalesce((SELECT list(q.code ORDER BY q.code)
            FROM lexical_sense_qualifiers q WHERE q.sense_id = s.id), []),
        regions := coalesce((SELECT list(r.region ORDER BY r.region)
            FROM lexical_sense_regions r WHERE r.sense_id = s.id), []),
        classifiers := coalesce((SELECT list(struct_pack(entry_id := c.target_entry_id,
            sense_id := c.target_sense_id) ORDER BY c.relation_order)
            FROM lexical_classifiers c WHERE c.sense_id = s.id), []),
        grammar := coalesce((SELECT list(struct_pack(pattern_id := g.pattern_id,
            role := g.role, note := g.note) ORDER BY g.pattern_id, g.role)
            FROM lexical_grammar_links g WHERE g.sense_id = s.id), []),
        relations := coalesce((SELECT list(struct_pack(kind := r.kind,
            target := struct_pack(entry_id := r.target_entry_id, sense_id := r.target_sense_id))
            ORDER BY r.relation_order) FROM lexical_relations r
            WHERE r.entry_id = e.id AND r.sense_id = s.id), [])
    ) ORDER BY s.sense_order) FROM lexical_senses s
        WHERE s.entry_id = e.id AND s.id = $2), []) AS senses,
    coalesce((SELECT list(struct_pack(kind := r.kind,
        target := struct_pack(entry_id := r.target_entry_id, sense_id := r.target_sense_id))
        ORDER BY r.relation_order) FROM lexical_relations r
        WHERE r.entry_id = e.id AND r.sense_id IS NULL), []) AS relations
FROM lexical_entries e WHERE e.id = $1
"#;

pub const DIGEST: &str = "SELECT sha256(from_hex($1)) AS digest";
pub const DISCOVER_SUBJECT_IDS: &str = r#"
SELECT DISTINCT representation_id FROM visual_family_members
WHERE family_id IN (SELECT unnest(json_extract_string($1, '$[*]')))
ORDER BY representation_id LIMIT 8
"#;

pub const SEED_JOBS: &str = r#"
INSERT INTO refinement_jobs (target,capability_id,target_type_id,entry_id,sense_id,state)
SELECT 'visual:sense:' || s.entry_id::VARCHAR || ':' || s.id::VARCHAR,3,2,s.entry_id,s.id,'pending'
FROM lexical_senses s
LEFT JOIN visual_assessments a ON a.entry_id=s.entry_id AND a.sense_id=s.id
    AND a.methodology_id='zipeek-visual-representation' AND a.version=3
WHERE ($1 IS NULL OR s.entry_id=$1) AND (a.sense_id IS NULL OR NOT a.input_current)
ON CONFLICT (target) DO NOTHING
"#;

pub const RECONCILE_JOBS: &str = r#"
UPDATE refinement_jobs j SET
    state=CASE WHEN EXISTS (SELECT 1 FROM visual_assessments a
        WHERE a.sense_id=j.sense_id AND a.methodology_id='zipeek-visual-representation' AND a.version=3
        AND (a.review_status='reviewed' OR EXISTS (SELECT 1 FROM visual_assessment_representations l
            WHERE l.methodology_id=a.methodology_id AND l.version=a.version AND l.sense_id=a.sense_id AND l.review_status='reviewed')))
        THEN 'deferred' ELSE 'pending' END,
    retry_limit=attempts+3,retry_at=NULL,finished_at=NULL,updated_at=current_timestamp
WHERE j.capability_id=3 AND ($1 IS NULL OR j.entry_id=$1)
    AND j.state IN ('pending','completed')
    AND NOT EXISTS (SELECT 1 FROM visual_assessments a WHERE a.sense_id=j.sense_id
        AND a.methodology_id='zipeek-visual-representation' AND a.version=3 AND a.input_current)
"#;

pub const EXISTING_INPUTS: &str = r#"
SELECT sense_id, input_sha256, input_current FROM visual_assessments
WHERE methodology_id = $1 AND version = $2 AND entry_id = $3
ORDER BY sense_id
"#;

pub const SET_CURRENT: &str = r#"
UPDATE visual_assessments SET input_current = $4
WHERE methodology_id = $1 AND version = $2 AND sense_id = $3
"#;

pub const INSERT_FAMILY: &str = r#"
INSERT INTO visual_families (family_id, label, normalized_label, definition,
    origin, model_provider, model_name, proposal_sha256, review_status)
VALUES ($1, $2, $3, $4, 'ai_assisted', $5, $6, $7, 'pending')
"#;

pub const INSERT_SUBJECT: &str = r#"
INSERT INTO visual_representations (representation_id, kind_id, visual_subject,
    origin, model_provider, model_name, proposal_sha256, review_status)
VALUES ($1, $2, $3, 'ai_assisted', $4, $5, $6, 'pending')
"#;

pub const INSERT_FAMILY_MEMBER: &str = r#"
INSERT INTO visual_family_members (representation_id, family_id) VALUES ($1, $2)
"#;

pub const INSERT_ASSESSMENT: &str = r#"
INSERT INTO visual_assessments (methodology_id, version, entry_id, sense_id,
    rationale, input_sha256, input_current, origin, model_provider,
    model_name, proposal_sha256, review_status)
VALUES ($1, $2, $3, $4, $5, $6, true, 'ai_assisted', $7, $8, $9, 'pending')
"#;

pub const INSERT_RESULT: &str = r#"
INSERT INTO visual_assessment_results (methodology_id, version, sense_id, outcome_id)
VALUES ($1,$2,$3,$4)
"#;

pub const REPLACE_PENDING: &str = r#"
UPDATE visual_assessments SET rationale = $4,
    input_sha256 = $5, input_current = true, origin = 'ai_assisted',
    model_provider = $6, model_name = $7, proposal_sha256 = $8
WHERE methodology_id = $1 AND version = $2 AND sense_id = $3 AND review_status = 'pending'
"#;

pub const REPLACE_OUTCOME: &str = r#"
UPDATE visual_assessment_results SET outcome_id = $4
WHERE methodology_id = $1 AND version = $2 AND sense_id = $3
    AND outcome_id <> $4
"#;

pub const DELETE_PENDING_LINKS: &str = r#"
DELETE FROM visual_assessment_representations
WHERE methodology_id = $1 AND version = $2 AND sense_id = $3 AND review_status = 'pending'
"#;

pub const INSERT_LINK: &str = r#"
INSERT INTO visual_assessment_representations (methodology_id, version, sense_id,
    representation_id, interpretation_id, rationale, rank, review_status)
VALUES ($1, $2, $3, $4, $5, $6, $7, 'pending')
"#;
