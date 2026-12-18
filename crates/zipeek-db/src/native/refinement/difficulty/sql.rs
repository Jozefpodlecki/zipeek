pub const FRAMEWORK: &str = "SELECT framework_id AS id,version,reference_population,status,min_score AS minimum,max_score AS maximum,minimum_weight_coverage,aggregation_method AS aggregation,rounding_method AS rounding,missing_policy,weight_unit FROM difficulty_frameworks WHERE framework_id = 'zipeek-difficulty' AND version = 1";
pub const LEVELS: &str = "SELECT level AS score,label,description FROM difficulty_levels WHERE framework_id = 'zipeek-difficulty' AND version = 1 ORDER BY level";
pub const METRICS: &str = "SELECT metric_id AS id,weight,assessment_method,description FROM difficulty_metrics WHERE framework_id = 'zipeek-difficulty' AND version = 1 AND entity_type = 'vocabulary' ORDER BY metric_order";
pub const RUBRICS: &str = "SELECT metric_id,score,description FROM difficulty_metric_rubrics WHERE framework_id = 'zipeek-difficulty' AND version = 1 AND entity_type = 'vocabulary' ORDER BY metric_id,score";
pub const CALIBRATION_STATUS: &str = "SELECT calibration_status AS status FROM difficulty_frameworks WHERE framework_id = 'zipeek-difficulty' AND version = 1";
pub const CALIBRATION_EXAMPLES: &str = "SELECT example_order,display,meaning,rationale FROM difficulty_calibration_examples WHERE framework_id = 'zipeek-difficulty' AND version = 1 AND entity_type = 'vocabulary' ORDER BY example_order";
pub const CALIBRATION_VALUES: &str = "SELECT example_order,metric_id,score FROM difficulty_calibration_values WHERE framework_id = 'zipeek-difficulty' AND version = 1 AND entity_type = 'vocabulary' ORDER BY example_order,metric_id";
pub const ENTRY: &str = "SELECT simplified,traditional,pinyin_numeric AS pinyin,kind,expression_subtype,literal_gloss FROM lexical_entries WHERE id = $1";
pub const FORMS: &str = "SELECT form_order,kind,simplified,traditional,pinyin FROM lexical_forms WHERE entry_id = $1 ORDER BY form_order";
pub const FORM_SENSES: &str = "SELECT form_order,sense_id FROM lexical_form_senses WHERE entry_id = $1 ORDER BY form_order,sense_id";
pub const DIGEST: &str = "SELECT sha256($1) AS digest";
pub const FRAMEWORK_EXISTS: &str = "SELECT framework_id FROM difficulty_frameworks WHERE framework_id = 'zipeek-difficulty' AND version = 1";
pub const DETAILS: &str = "SELECT framework_id,version,input_sha256,input_current,review_status,model_provider,model_name,assessed_weight,score_hundredths,level FROM difficulty_assessment_details WHERE framework_id = 'zipeek-difficulty' AND version = 1 AND entity_type = 'vocabulary' AND entry_id = $1 AND sense_id IS NOT DISTINCT FROM $2";
pub const DETAIL_METRICS: &str = "SELECT v.metric_id,v.score,v.rationale FROM difficulty_assessment_values v JOIN difficulty_metrics m USING (framework_id,version,entity_type,metric_id) WHERE v.framework_id = 'zipeek-difficulty' AND v.version = 1 AND v.entity_type = 'vocabulary' AND v.target_key = $1 ORDER BY m.metric_order";
pub const EXISTING_INPUTS: &str = "SELECT sense_id,input_sha256,input_current FROM difficulty_assessment_details WHERE framework_id = 'zipeek-difficulty' AND version = 1 AND entity_type = 'vocabulary' AND entry_id = $1";
pub const SET_CURRENT: &str = "UPDATE difficulty_assessment_results SET input_current = $1 WHERE framework_id = 'zipeek-difficulty' AND version = 1 AND entity_type = 'vocabulary' AND target_key IN (SELECT target_key FROM difficulty_assessments WHERE framework_id = 'zipeek-difficulty' AND version = 1 AND entity_type = 'vocabulary' AND entry_id = $2 AND sense_id IS NOT DISTINCT FROM $3)";

pub const SEED_JOBS: &str = r#"
INSERT INTO refinement_jobs (target,capability_id,target_type_id,entry_id,sense_id,state,priority,error)
SELECT CASE WHEN t.sense_id IS NULL THEN 'difficulty:entry:' || t.entry_id::VARCHAR ELSE 'difficulty:sense:' || t.entry_id::VARCHAR || ':' || t.sense_id::VARCHAR END, (SELECT id FROM refinement_capabilities WHERE code = 'difficulty'), CASE WHEN t.sense_id IS NULL THEN (SELECT id FROM refinement_target_types WHERE code = 'entry') ELSE (SELECT id FROM refinement_target_types WHERE code = 'sense') END, t.entry_id, t.sense_id, CASE WHEN a.review_status = 'reviewed' THEN 'deferred' ELSE 'pending' END, CASE WHEN e.hsk2_level IS NOT NULL OR e.hsk3_level IS NOT NULL THEN 10 ELSE 0 END, CASE WHEN a.review_status = 'reviewed' THEN 'Stale reviewed assessment requires editorial replacement' ELSE NULL END
FROM (SELECT id AS entry_id,NULL::UINTEGER AS sense_id FROM lexical_entries WHERE ($1 IS NULL OR id = $1) UNION ALL SELECT entry_id,id FROM lexical_senses WHERE ($1 IS NULL OR entry_id = $1)) t
JOIN lexical_entry_proficiency_projection e
    ON e.id = t.entry_id
LEFT JOIN difficulty_assessment_details a
    ON a.framework_id = 'zipeek-difficulty'
    AND a.version = 1
    AND a.entity_type = 'vocabulary'
    AND a.entry_id = t.entry_id
    AND a.sense_id IS NOT DISTINCT FROM t.sense_id
WHERE a.target_key IS NULL OR NOT a.input_current
ON CONFLICT (target) DO NOTHING
"#;
pub const DEFER_REVIEWED: &str = r#"
UPDATE refinement_jobs j
SET state = 'deferred',error = 'Stale reviewed assessment requires editorial replacement',retry_at = NULL,updated_at = current_timestamp
WHERE j.capability_id = (SELECT id FROM refinement_capabilities WHERE code = 'difficulty')
    AND j.state NOT IN ('running','deferred')
    AND ($1 IS NULL OR j.entry_id = $1)
    AND EXISTS (SELECT 1 FROM difficulty_assessment_details a WHERE a.framework_id = 'zipeek-difficulty' AND a.version = 1 AND a.entity_type = 'vocabulary' AND a.entry_id = j.entry_id AND a.sense_id IS NOT DISTINCT FROM j.sense_id AND a.review_status = 'reviewed' AND NOT a.input_current)
"#;
pub const REQUEUE_STALE_COMPLETED: &str = r#"
UPDATE refinement_jobs j
SET state = 'pending',retry_limit = attempts + 3,retry_at = NULL,error = NULL,finished_at = NULL,updated_at = current_timestamp
WHERE j.capability_id = (SELECT id FROM refinement_capabilities WHERE code = 'difficulty')
    AND j.state = 'completed'
    AND NOT EXISTS (SELECT 1 FROM difficulty_assessment_details a WHERE a.framework_id = 'zipeek-difficulty' AND a.version = 1 AND a.entity_type = 'vocabulary' AND a.entry_id = j.entry_id AND a.sense_id IS NOT DISTINCT FROM j.sense_id AND (a.input_current OR a.review_status = 'reviewed'))
"#;
pub const REQUEUE_CHANGED_ENTRY: &str = r#"
UPDATE refinement_jobs j
SET state = 'pending',retry_limit = attempts + 3,retry_at = NULL,error = NULL,finished_at = NULL,updated_at = current_timestamp
WHERE j.capability_id = (SELECT id FROM refinement_capabilities WHERE code = 'difficulty')
    AND j.entry_id = $1
    AND j.state <> 'running'
    AND NOT EXISTS (SELECT 1 FROM difficulty_assessment_details a WHERE a.framework_id = 'zipeek-difficulty' AND a.version = 1 AND a.entity_type = 'vocabulary' AND a.entry_id = j.entry_id AND a.sense_id IS NOT DISTINCT FROM j.sense_id AND (a.input_current OR a.review_status = 'reviewed'))
"#;

pub const REQUEUE_CURRENT_DEFERRED: &str = r#"
UPDATE refinement_jobs j
SET state = 'pending',retry_limit = attempts + 3,retry_at = NULL,error = NULL,finished_at = NULL,updated_at = current_timestamp
WHERE j.capability_id = (SELECT id FROM refinement_capabilities WHERE code = 'difficulty')
    AND j.state = 'deferred'
    AND j.error = 'Stale reviewed assessment requires editorial replacement'
    AND ($1 IS NULL OR j.entry_id = $1)
    AND EXISTS (SELECT 1 FROM difficulty_assessment_details a WHERE a.framework_id = 'zipeek-difficulty' AND a.version = 1 AND a.entity_type = 'vocabulary' AND a.entry_id = j.entry_id AND a.sense_id IS NOT DISTINCT FROM j.sense_id AND a.input_current)
"#;

pub const INSERT_IDENTITY: &str = "INSERT INTO difficulty_assessments (framework_id,version,entity_type,target_key,entry_id,sense_id) VALUES ('zipeek-difficulty',1,'vocabulary',$1,$2,$3)";
pub const INSERT_ASSESSMENT: &str = "INSERT INTO difficulty_assessment_results (framework_id,version,entity_type,target_key,origin,model_provider,model_name,proposal_sha256,input_sha256,input_current,editorial_note,review_status,assessed_weight,score_hundredths,level) VALUES ('zipeek-difficulty',1,'vocabulary',$1,'ai_assisted',$2,$3,$4,$5,true,$6,'pending',$7,$8,$9)";
pub const REPLACE_PENDING: &str = "UPDATE difficulty_assessment_results SET origin = 'ai_assisted',model_provider = $2,model_name = $3,proposal_sha256 = $4,input_sha256 = $5,input_current = true,editorial_note = $6,review_status = 'pending',assessed_weight = $7,score_hundredths = $8,level = $9 WHERE framework_id = 'zipeek-difficulty' AND version = 1 AND entity_type = 'vocabulary' AND target_key = $1 AND review_status = 'pending'";
pub const UPSERT_VALUE: &str = "INSERT INTO difficulty_assessment_values (framework_id,version,entity_type,target_key,metric_id,score,rationale) VALUES ('zipeek-difficulty',1,'vocabulary',$1,$2,$3,$4) ON CONFLICT (framework_id,version,entity_type,target_key,metric_id) DO UPDATE SET score = excluded.score,rationale = excluded.rationale";

pub const COVERAGE: &str = "WITH targets AS (SELECT (SELECT count(*) FROM lexical_entries) AS entry_targets,(SELECT count(*) FROM lexical_senses) AS sense_targets), assessments AS (SELECT count(*) FILTER (WHERE a.input_current AND a.review_status = 'pending') AS current_pending,count(*) FILTER (WHERE a.input_current AND a.review_status = 'reviewed') AS current_reviewed,count(*) FILTER (WHERE NOT a.input_current) AS stale_or_unbound,count(*) FILTER (WHERE a.input_current AND a.sense_id IS NOT NULL AND v.score IS NOT NULL) AS current_sense_visual,count(*) FILTER (WHERE a.input_current AND a.review_status = 'reviewed' AND a.sense_id IS NOT NULL AND v.score IS NOT NULL) AS reviewed_sense_visual FROM difficulty_assessment_details a LEFT JOIN difficulty_assessment_values v ON v.framework_id = a.framework_id AND v.version = a.version AND v.entity_type = a.entity_type AND v.target_key = a.target_key AND v.metric_id = 'visual' WHERE a.framework_id = 'zipeek-difficulty' AND a.version = 1 AND a.entity_type = 'vocabulary') SELECT targets.*,assessments.*,entry_targets + sense_targets - current_pending - current_reviewed - stale_or_unbound AS missing FROM targets CROSS JOIN assessments WHERE EXISTS (SELECT 1 FROM difficulty_frameworks WHERE framework_id = 'zipeek-difficulty' AND version = 1)";
