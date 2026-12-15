use crate::refinement::HistoryView;

pub const OWNED_SENSE: &str = "SELECT id FROM lexical_senses WHERE id = $1 AND entry_id = $2";

pub const UPDATE_SENSE: &str = "UPDATE lexical_senses SET definition = $1, definition_zh = $2, usage_note = $3 WHERE id = $4 AND entry_id = $5";

pub const NEXT_SENSE_ID: &str = "SELECT greatest(coalesce(max(id),0), (SELECT max(sense_id_high_water) FROM lexical_metadata)) + 1 AS id FROM lexical_senses";

pub const INSERT_SENSE: &str = "INSERT INTO lexical_senses (id,entry_id,sense_order,definition,definition_zh,usage_note) VALUES ($1,$2,$3,$4,$5,$6)";

pub const ADVANCE_SENSE_ID: &str = "UPDATE lexical_metadata SET sense_id_high_water = $1";

pub const INSERT_GLOSS: &str =
    "INSERT INTO lexical_glosses (sense_id,gloss_order,gloss) VALUES ($1,$2,$3)";

pub const INSERT_POS: &str = "INSERT INTO lexical_sense_pos (sense_id,code) VALUES ($1,$2)";

pub const ACTIVE_CATEGORY: &str = "SELECT id FROM categories WHERE id = $1 AND status = 'active'";

pub const INSERT_CATEGORY: &str =
    "INSERT INTO lexical_sense_categories (sense_id,category_id) VALUES ($1,$2)";

pub const INSERT_QUALIFIER: &str =
    "INSERT INTO lexical_sense_qualifiers (sense_id,code) VALUES ($1,$2)";

pub const INSERT_REGION: &str =
    "INSERT INTO lexical_sense_regions (sense_id,region) VALUES ($1,$2)";

pub const DELETE_SUMMARY: &str = "DELETE FROM word_summaries WHERE word_id = $1";

pub const DELETE_NORMALIZED_GLOSSES: &str = "DELETE FROM word_english_glosses WHERE word_id = $1";

pub const SELECT_ENTRY: &str = "SELECT id FROM lexical_entries WHERE id = $1";

pub const REFRESH_SEARCH_DOCUMENT: &str = "UPDATE word_search_documents SET english_text = coalesce((SELECT string_agg(text,' ' ORDER BY sense_order) FROM (SELECT s.sense_order, concat_ws(' ',string_agg(g.gloss,' ' ORDER BY g.gloss_order),s.definition) AS text FROM lexical_senses AS s LEFT JOIN lexical_glosses AS g ON g.sense_id = s.id WHERE s.entry_id = $1 GROUP BY s.sense_order,s.definition) AS meanings),'') WHERE word_id = $1";

pub const MARK_SEARCH_DIRTY: &str =
    "INSERT INTO lexical_search_updates (word_id) VALUES ($1) ON CONFLICT DO NOTHING";

pub const CHECK_EVIDENCE: &str = "SELECT r.record_id FROM lexical_raw_records AS r JOIN lexical_source_references AS ref ON ref.snapshot_id = r.snapshot_id AND ref.record_id = r.record_id WHERE ref.entry_id = $1 AND r.snapshot_id = $2 AND r.record_id = $3 LIMIT 1";

pub const MAX_SENSE_ORDER: &str =
    "SELECT coalesce(max(sense_order),0) AS maximum FROM lexical_senses WHERE entry_id = $1";

pub const INSERT_EVIDENCE: &str = "INSERT INTO lexical_source_references (entry_id,sense_id,form_order,reference_order,snapshot_id,record_id,original_text) VALUES ($1,$2,NULL,$3,$4,$5,NULL)";

pub const INSERT_CHANGE: &str = "INSERT INTO refinement_changes (target,attempt,entry_id,previous_revision,new_revision,previous_values,changes,evidence,attribution,validation,summary) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,'validated',$10)";

pub const COMPLETE_JOB: &str = "UPDATE refinement_jobs SET state = 'completed', error = NULL, retry_at = NULL, finished_at = current_timestamp, updated_at = current_timestamp WHERE target = $1";

pub const COMPLETE_ATTEMPT: &str = "UPDATE refinement_attempts SET state = 'completed', finished_at = current_timestamp, latency_ms = $1, provider = $2, model = $3, reasoning = $4, contract = $5, outcome = $6, rationale = $7 WHERE target = $8 AND attempt = $9";

pub const UNREVERTED_CHANGE: &str =
    "SELECT * FROM refinement_changes WHERE id = $1 AND reverted_by IS NULL";

pub const RUNNING_ENTRY_JOB: &str =
    "SELECT target FROM refinement_jobs WHERE entry_id = $1 AND state = 'running' LIMIT 1";

pub const UPDATE_CLASSIFICATION: &str =
    "UPDATE lexical_entries SET kind = $1, expression_subtype = $2 WHERE id = $3";

pub const UPDATE_REVISION: &str = "UPDATE lexical_revisions SET revision = $1 WHERE entry_id = $2";

pub const MARK_REVERTED: &str =
    "UPDATE refinement_changes SET reverted_by = $1 WHERE id = $2";

pub const ENTRY_SENSES: &str = "SELECT id,definition,definition_zh,usage_note FROM lexical_senses WHERE entry_id = $1 ORDER BY sense_order";

pub const SENSE_GLOSSES: &str =
    "SELECT gloss FROM lexical_glosses WHERE sense_id = $1 ORDER BY gloss_order";

pub const SENSE_POS: &str = "SELECT code FROM lexical_sense_pos WHERE sense_id = $1 ORDER BY code";

pub const SENSE_CATEGORIES: &str =
    "SELECT category_id FROM lexical_sense_categories WHERE sense_id = $1 ORDER BY category_id";

pub const SENSE_QUALIFIERS: &str =
    "SELECT code FROM lexical_sense_qualifiers WHERE sense_id = $1 ORDER BY code";

pub const SENSE_REGIONS: &str =
    "SELECT region FROM lexical_sense_regions WHERE sense_id = $1 ORDER BY region";

pub const ENTRY_DETAILS: &str = "SELECT e.*, coalesce(r.revision,0) AS revision FROM lexical_entry_proficiency_projection AS e LEFT JOIN lexical_revisions AS r ON r.entry_id = e.id WHERE e.id = $1";

pub const ENTRY_FORMS: &str =
    "SELECT * FROM lexical_form_proficiency_projection WHERE entry_id = $1 ORDER BY form_order LIMIT 32";

pub const ENTRY_RELATIONS: &str =
    "SELECT * FROM lexical_relations WHERE entry_id = $1 ORDER BY relation_order LIMIT 32";

pub const ENTRY_EVIDENCE: &str = "SELECT DISTINCT r.*, s.filename, s.attribution, s.license FROM lexical_source_references AS ref JOIN lexical_raw_records AS r ON r.snapshot_id = ref.snapshot_id AND r.record_id = ref.record_id JOIN lexical_source_snapshots AS s ON s.id = r.snapshot_id WHERE ref.entry_id = $1 ORDER BY r.snapshot_id, r.record_id LIMIT 32";

pub const JOB_STATES: &str = r#"
SELECT c.code AS capability,j.state,count(*) AS count
FROM refinement_jobs AS j
JOIN refinement_capabilities AS c
    ON c.id = j.capability_id
GROUP BY 1,2
ORDER BY 1,2
"#;

pub const JOB_TOTALS: &str = "SELECT (SELECT count(*) FROM lexical_entries) AS lexical_entries, (SELECT count(*) FROM lexical_raw_records) AS raw_records, (SELECT count(*) FROM refinement_jobs WHERE entry_id IS NOT NULL) AS eligible_jobs, (SELECT count(DISTINCT entry_id) FROM refinement_changes) AS refined_entries";

pub const EVENT_HISTORY: &str = r#"
SELECT v.id,v.target,v.attempt,v.stage,v.payload,epoch_ms(v.created_at)::UBIGINT AS timestamp_ms,e.simplified AS headword
FROM refinement_events AS v
LEFT JOIN refinement_jobs AS j
    ON j.target = v.target
LEFT JOIN refinement_capabilities AS c
    ON c.id = j.capability_id
LEFT JOIN lexical_entries AS e
    ON e.id = j.entry_id
WHERE ($1 IS NULL OR v.target = $1)
    AND ($2 = '' OR contains(v.target,$2) OR contains(e.simplified,$2) OR contains(e.traditional,$2))
    AND ($3 IS NULL OR v.stage = $3)
    AND ($6 IS NULL OR c.code = $6)
ORDER BY v.id DESC
LIMIT $4
OFFSET $5
"#;

pub const JOB_DETAILS: &str = r#"
SELECT j.target, rc.code AS capability, j.entry_id, j.sense_id,
       j.state, j.attempts, j.priority, e.simplified, e.traditional, j.error,
       (SELECT count(*)::UBIGINT FROM refinement_changes AS c
        WHERE c.target = j.target AND c.attempt = j.attempts) AS committed_changes,
       (SELECT count(*)::UBIGINT FROM refinement_changes AS c
        WHERE c.target = j.target AND c.attempt = j.attempts AND c.reverted_by IS NULL) AS active_changes,
       a.outcome, a.rationale,
       (SELECT c.summary FROM refinement_changes AS c
        WHERE c.target = j.target AND c.attempt = j.attempts
        ORDER BY c.id DESC LIMIT 1) AS summary
FROM refinement_jobs AS j
JOIN refinement_capabilities AS rc
    ON rc.id = j.capability_id
LEFT JOIN refinement_attempts AS a
    ON a.target = j.target
    AND a.attempt = j.attempts
LEFT JOIN lexical_entries AS e
    ON e.id = j.entry_id
WHERE j.target = $1
    AND ($2 IS NULL OR rc.code = $2)
"#;

pub const JOB_ATTEMPTS: &str = "SELECT a.target,a.attempt,a.state,a.error,a.latency_ms,a.outcome,a.rationale,epoch_ms(a.started_at)::UBIGINT AS started_at_ms FROM refinement_attempts AS a WHERE a.target = $1 ORDER BY a.attempt DESC LIMIT 64";

pub const JOB_CHANGES: &str = "SELECT c.id,c.target,c.entry_id,c.previous_revision,c.new_revision,c.attribution,c.changes,c.summary FROM refinement_changes AS c WHERE c.target = $1 ORDER BY c.id DESC LIMIT 64";

pub const JOB_EVENTS: &str = "SELECT v.id,v.target,v.attempt,v.stage,v.payload,epoch_ms(v.created_at)::UBIGINT AS timestamp_ms,e.simplified AS headword FROM refinement_events AS v LEFT JOIN refinement_jobs AS j ON j.target = v.target LEFT JOIN lexical_entries AS e ON e.id = j.entry_id WHERE v.target = $1 ORDER BY v.id DESC LIMIT 128";

pub const RUNNING_CLAIM: &str = r#"
SELECT c.code AS capability, j.entry_id, j.sense_id, j.snapshot_id, j.record_id, j.revision
FROM refinement_jobs AS j
JOIN refinement_capabilities AS c
    ON c.id = j.capability_id
WHERE j.target = $1
    AND j.attempts = $2
    AND j.state = 'running'
"#;

pub const PREPARED: &str = r#"
SELECT count(*) AS count
FROM information_schema.tables
WHERE table_schema = 'main'
    AND table_catalog = current_database()
    AND table_name IN ('refinement_jobs','lexical_refinement_jobs')
"#;

pub const REFINEMENT_SCHEMA: &str = r#"
WITH expected(table_name, column_name, data_type, is_nullable) AS (
    VALUES
        ('refinement_capabilities', 'id', 'UTINYINT', 'NO'),
        ('refinement_capabilities', 'code', 'VARCHAR', 'NO'),
        ('refinement_capabilities', 'name', 'VARCHAR', 'NO'),
        ('refinement_target_types', 'id', 'UTINYINT', 'NO'),
        ('refinement_target_types', 'code', 'VARCHAR', 'NO'),
        ('refinement_capability_targets', 'capability_id', 'UTINYINT', 'NO'),
        ('refinement_capability_targets', 'target_type_id', 'UTINYINT', 'NO'),
        ('refinement_jobs', 'capability_id', 'UTINYINT', 'NO'),
        ('refinement_jobs', 'target_type_id', 'UTINYINT', 'NO'),
        ('refinement_jobs', 'sense_id', 'UINTEGER', 'YES'),
        ('refinement_attempts', 'outcome', 'VARCHAR', 'YES'),
        ('refinement_attempts', 'rationale', 'VARCHAR', 'YES'),
        ('refinement_changes', 'summary', 'JSON', 'NO'),
        ('refinement_events', 'target', 'VARCHAR', 'NO')
), actual AS (
    SELECT table_name, column_name, data_type, is_nullable
    FROM information_schema.columns
    WHERE table_schema = 'main' AND table_catalog = current_database()
)
SELECT CASE WHEN NOT EXISTS (
    SELECT * FROM expected EXCEPT SELECT * FROM actual
) AND NOT EXISTS (
    SELECT 1 FROM actual WHERE table_name = 'lexical_refinement_jobs'
) THEN 1 ELSE 0 END::UBIGINT AS count
"#;

pub const REFINEMENT_REGISTRY: &str = r#"
SELECT CASE WHEN
    (SELECT count(*) FROM refinement_capabilities) = 4
    AND (SELECT count(*) FROM refinement_capabilities WHERE (id, code) IN (
        (1, 'lexical'), (2, 'difficulty'), (3, 'visual_representation'), (4, 'examples')
    )) = 4
    AND (SELECT count(*) FROM refinement_target_types) = 3
    AND (SELECT count(*) FROM refinement_target_types WHERE (id, code) IN (
        (1, 'entry'), (2, 'sense'), (3, 'source_record')
    )) = 3
    AND (SELECT count(*) FROM refinement_capability_targets) = 6
    AND (SELECT count(*) FROM refinement_capability_targets WHERE (capability_id, target_type_id) IN (
        (1, 1), (1, 3), (2, 1), (2, 2), (3, 2), (4, 2)
    )) = 6
THEN 1 ELSE 0 END::UBIGINT AS count
"#;

pub const SEED_REVISIONS: &str = "INSERT INTO lexical_revisions (entry_id, revision) SELECT id, 0 FROM lexical_entries ON CONFLICT DO NOTHING";

pub const SEED_ENTRY_JOBS: &str = r#"
INSERT INTO refinement_jobs (target,capability_id,target_type_id,entry_id,state,priority)
SELECT 'entry:' || id::VARCHAR, (SELECT id FROM refinement_capabilities WHERE code = 'lexical'), (SELECT id FROM refinement_target_types WHERE code = 'entry'), id, 'pending', CASE WHEN hsk2_level IS NOT NULL OR hsk3_level IS NOT NULL THEN 10 ELSE 0 END
FROM lexical_entry_proficiency_projection
WHERE review_status = 'pending'
    AND id NOT IN (SELECT entry_id FROM lexical_authored_entries)
ON CONFLICT DO NOTHING
"#;

pub const SEED_SOURCE_JOBS: &str = r#"
INSERT INTO refinement_jobs (target,capability_id,target_type_id,snapshot_id,record_id,state,priority,error)
SELECT 'source:' || snapshot_id::VARCHAR || ':' || record_id::VARCHAR, (SELECT id FROM refinement_capabilities WHERE code = 'lexical'), (SELECT id FROM refinement_target_types WHERE code = 'source_record'), snapshot_id, record_id, 'blocked', 0, $1
FROM lexical_source_resolutions
WHERE entry_id IS NULL
    AND status <> 'invalid'
ON CONFLICT DO NOTHING
"#;

pub const INTERRUPT_ATTEMPTS: &str = "UPDATE refinement_attempts SET state = 'interrupted', finished_at = current_timestamp WHERE state = 'running'";

pub const BLOCK_SOURCE_JOBS: &str = r#"
UPDATE refinement_jobs
SET state = 'blocked', error = $1, retry_at = NULL, updated_at = current_timestamp
WHERE capability_id = (SELECT id FROM refinement_capabilities WHERE code = 'lexical')
    AND entry_id IS NULL
    AND state IN ('pending','running','retry_scheduled','deferred')
"#;

pub const RECOVER_JOBS: &str = "UPDATE refinement_jobs SET state = 'retry_scheduled', retry_limit = greatest(retry_limit + 1, attempts + 1), retry_at = current_timestamp, error = 'Interrupted application session', updated_at = current_timestamp WHERE entry_id IS NOT NULL AND state = 'running'";

pub const RAW_RECORD: &str = "SELECT r.*, s.filename, s.attribution, s.license, s.sha256 AS source_sha256 FROM lexical_raw_records AS r JOIN lexical_source_snapshots AS s ON s.id = r.snapshot_id WHERE r.snapshot_id = $1 AND r.record_id = $2";

pub const SEARCH_HEADWORDS: &str = "SELECT id, simplified, traditional, pinyin_numeric, kind FROM lexical_entries WHERE simplified = $1 OR traditional = $1 ORDER BY id LIMIT 12";

pub const SEARCH_CATEGORIES: &str = "SELECT c.id,c.slug,c.label,c.description,c.parent_id,p.label AS parent_label FROM categories AS c LEFT JOIN categories AS p ON p.id = c.parent_id WHERE c.status = 'active' AND (contains(lower(c.label),lower($1)) OR contains(lower(c.slug),lower($1)) OR contains(lower(c.description),lower($1))) ORDER BY CASE WHEN lower(c.label) = lower($1) OR lower(c.slug) = lower($1) THEN 0 WHEN contains(lower(c.label),lower($1)) THEN 1 ELSE 2 END,c.id LIMIT 12";

pub const SEARCH_GRAMMAR: &str = "SELECT id,label,explanation FROM grammar_patterns WHERE contains(lower(label),lower($1)) OR contains(lower(explanation),lower($1)) ORDER BY id LIMIT 8";

pub const EXTEND_RETRY_BUDGET: &str = "UPDATE refinement_jobs SET retry_limit = greatest(retry_limit + 1, attempts + 1) WHERE target = $1";

pub const FINISH_JOB: &str = "UPDATE refinement_jobs SET state = $1, error = $2, retry_at = CASE WHEN $1 = 'retry_scheduled' THEN current_timestamp + $3 * INTERVAL '1 millisecond' ELSE NULL END, updated_at = current_timestamp, finished_at = current_timestamp WHERE target = $4";

pub const FINISH_ATTEMPT: &str = "UPDATE refinement_attempts SET state = $1, error = $2, latency_ms = $3, finished_at = current_timestamp, outcome = $6, rationale = $7, provider = $8, model = $9, reasoning = $10, contract = $11 WHERE target = $4 AND attempt = $5";

pub const INSERT_EVENT: &str =
    "INSERT INTO refinement_events (target,attempt,stage,payload) VALUES ($1,$2,$3,$4)";

pub const TOUCH_JOB: &str =
    "UPDATE refinement_jobs SET updated_at = current_timestamp WHERE target = $1";

pub const PRUNE_EVENTS: &str = "DELETE FROM refinement_events WHERE id < (SELECT CASE WHEN max(id) > 10000 THEN max(id) - 10000 ELSE 0 END FROM refinement_events)";

pub const RETRY_JOBS: &str = r#"
UPDATE refinement_jobs
SET state = 'pending', retry_limit = attempts + 3, retry_at = NULL, error = NULL, updated_at = current_timestamp
WHERE entry_id IS NOT NULL
    AND capability_id = (SELECT id FROM refinement_capabilities WHERE code = $2)
    AND ($1 IS NULL OR target = $1)
    AND state IN ('failed','deferred','cancelled','stale')
"#;

pub const REVIEW_STATUS: &str = "SELECT review_status FROM lexical_entries WHERE id = $1";

pub const AUTHORED_ENTRY: &str =
    "SELECT entry_id FROM lexical_authored_entries WHERE entry_id = $1";

pub const ENQUEUE_JOB: &str = r#"
INSERT INTO refinement_jobs (target,capability_id,target_type_id,entry_id,state,priority)
VALUES ($1,(SELECT id FROM refinement_capabilities WHERE code = 'lexical'),(SELECT id FROM refinement_target_types WHERE code = 'entry'),$2,'pending',$3)
ON CONFLICT (target) DO UPDATE
SET state = CASE WHEN refinement_jobs.state = 'running' THEN 'running' ELSE 'pending' END, retry_limit = refinement_jobs.attempts + 3, priority = excluded.priority, retry_at = NULL, error = NULL, updated_at = now()
"#;

pub const SET_PRIORITY: &str = "UPDATE refinement_jobs SET priority = $1 WHERE target = $2";

pub const EXHAUST_JOBS: &str = r#"
UPDATE refinement_jobs
SET state = 'failed', error = 'Attempt budget exhausted'
WHERE entry_id IS NOT NULL
    AND capability_id = (SELECT id FROM refinement_capabilities WHERE code = $2)
    AND state IN ('pending','retry_scheduled')
    AND attempts >= greatest(retry_limit,$1)
"#;

pub const EXHAUST_ENTRY_JOB: &str = r#"
UPDATE refinement_jobs
SET state = 'failed', error = 'Attempt budget exhausted'
WHERE entry_id = $2
    AND capability_id = (SELECT id FROM refinement_capabilities WHERE code = $3)
    AND state IN ('pending','retry_scheduled')
    AND attempts >= greatest(retry_limit,$1)
"#;

pub const CLAIM_CANDIDATE: &str = r#"
SELECT j.target,c.code AS capability,j.entry_id,j.sense_id,j.snapshot_id,j.record_id,j.attempts
FROM refinement_jobs AS j
JOIN refinement_capabilities AS c
    ON c.id = j.capability_id
WHERE entry_id IS NOT NULL
    AND c.code = $2
    AND state IN ('pending','retry_scheduled')
    AND attempts < greatest(retry_limit,$1)
    AND (retry_at IS NULL OR retry_at <= current_timestamp)
ORDER BY priority DESC, target
LIMIT 1
"#;

pub const CLAIM_ENTRY_CANDIDATE: &str = r#"
SELECT j.target,c.code AS capability,j.entry_id,j.sense_id,j.snapshot_id,j.record_id,j.attempts
FROM refinement_jobs AS j
JOIN refinement_capabilities AS c
    ON c.id = j.capability_id
WHERE entry_id = $2
    AND c.code = $3
    AND state IN ('pending','retry_scheduled')
    AND attempts < greatest(retry_limit,$1)
    AND (retry_at IS NULL OR retry_at <= current_timestamp)
ORDER BY priority DESC, target
LIMIT 1
"#;

pub const ENTRY_REVISION: &str = "SELECT revision FROM lexical_revisions WHERE entry_id = $1";

pub const START_JOB: &str = "UPDATE refinement_jobs SET state = 'running', attempts = $1, revision = $2, retry_limit = greatest(retry_limit, $4), started_at = current_timestamp, updated_at = current_timestamp, error = NULL WHERE target = $3";

pub const START_ATTEMPT: &str =
    "INSERT INTO refinement_attempts (target,attempt,state) VALUES ($1,$2,'running')";

pub fn history(view: HistoryView) -> Option<String> {
    let (scope, order, error_column) = match view {
        HistoryView::Attempted => (
            "j.attempts > 0",
            "j.updated_at DESC, j.target ASC",
            "j.error",
        ),
        HistoryView::Queue => (
            "j.state IN ('pending','retry_scheduled','running','blocked')",
            "CASE WHEN j.state = 'running' THEN 0 WHEN j.state = 'blocked' THEN 2 ELSE 1 END, j.priority DESC, j.target ASC",
            "j.error",
        ),
        HistoryView::Events => return None,
        HistoryView::Errors => (
            "(j.state IN ('failed','retry_scheduled') AND j.error IS NOT NULL) OR EXISTS (SELECT 1 FROM refinement_attempts AS a WHERE a.target = j.target AND a.state IN ('failed','retry_scheduled') AND a.error IS NOT NULL)",
            "coalesce((SELECT max(a.finished_at) FROM refinement_attempts AS a WHERE a.target = j.target AND a.state IN ('failed','retry_scheduled') AND a.error IS NOT NULL), j.updated_at) DESC, j.target ASC",
            "coalesce(CASE WHEN j.state IN ('failed','retry_scheduled') THEN j.error END, (SELECT a.error FROM refinement_attempts AS a WHERE a.target = j.target AND a.state IN ('failed','retry_scheduled') AND a.error IS NOT NULL ORDER BY a.attempt DESC LIMIT 1))",
        ),
    };
    Some(format!(r#"
SELECT j.target, rc.code AS capability, j.entry_id, j.sense_id,
       j.state, j.attempts, j.priority, e.simplified, e.traditional,
       {error_column} AS error,
       (SELECT count(*)::UBIGINT FROM refinement_changes AS c
        WHERE c.target = j.target AND c.attempt = j.attempts) AS committed_changes,
       (SELECT count(*)::UBIGINT FROM refinement_changes AS c
        WHERE c.target = j.target AND c.attempt = j.attempts AND c.reverted_by IS NULL) AS active_changes,
       a.outcome, a.rationale,
       (SELECT c.summary FROM refinement_changes AS c
        WHERE c.target = j.target AND c.attempt = j.attempts
        ORDER BY c.id DESC LIMIT 1) AS summary
FROM refinement_jobs AS j
JOIN refinement_capabilities AS rc
    ON rc.id = j.capability_id
LEFT JOIN refinement_attempts AS a
    ON a.target = j.target AND a.attempt = j.attempts
LEFT JOIN lexical_entries AS e
    ON e.id = j.entry_id
WHERE ({scope})
    AND ($1 = '' OR contains(j.target,$1) OR contains(e.simplified,$1) OR contains(e.traditional,$1))
    AND ($2 IS NULL OR j.state = $2)
    AND ($5 IS NULL OR rc.code = $5)
ORDER BY {order}
LIMIT $3 OFFSET $4
"#
    ))
}
