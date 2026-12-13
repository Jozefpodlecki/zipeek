use super::{Connection, invalid, one, rows};
use crate::refinement::{
    HistoryRequest, HistoryView, MAX_HISTORY_PAGE_SIZE, RefinementError, SenseRevision,
};
use serde_json::{Value, json};

pub(super) fn senses(
    connection: &Connection,
    entry_id: u32,
) -> Result<Vec<SenseRevision>, RefinementError> {
    let mut result = Vec::new();
    for row in rows(
        connection,
        "SELECT id,definition,definition_zh,usage_note FROM lexical_senses WHERE entry_id = $1 ORDER BY sense_order",
        &[&entry_id],
    )? {
        let id = row["id"]
            .as_u64()
            .ok_or_else(|| invalid("invalid sense ID"))? as u32;
        let text = |name: &str| row[name].as_str().map(str::to_owned);
        let glosses = rows(
            connection,
            "SELECT gloss FROM lexical_glosses WHERE sense_id = $1 ORDER BY gloss_order",
            &[&id],
        )?
        .iter()
        .filter_map(|row| row["gloss"].as_str().map(str::to_owned))
        .collect();
        let parts_of_speech = rows(
            connection,
            "SELECT code FROM lexical_sense_pos WHERE sense_id = $1 ORDER BY code",
            &[&id],
        )?
        .iter()
        .map(|row| serde_json::from_value(row["code"].clone()).map_err(invalid))
        .collect::<Result<_, _>>()?;
        let category_ids = rows(connection,"SELECT category_id FROM lexical_sense_categories WHERE sense_id = $1 ORDER BY category_id",&[&id])?.iter().filter_map(|row| row["category_id"].as_u64().map(|id| id as u32)).collect();
        let qualifiers = rows(
            connection,
            "SELECT code FROM lexical_sense_qualifiers WHERE sense_id = $1 ORDER BY code",
            &[&id],
        )?
        .iter()
        .map(|row| serde_json::from_value(row["code"].clone()).map_err(invalid))
        .collect::<Result<_, _>>()?;
        let regions = rows(
            connection,
            "SELECT region FROM lexical_sense_regions WHERE sense_id = $1 ORDER BY region",
            &[&id],
        )?
        .iter()
        .filter_map(|row| row["region"].as_str().map(str::to_owned))
        .collect();
        result.push(SenseRevision {
            id: Some(id),
            glosses,
            definition: text("definition"),
            definition_zh: text("definition_zh"),
            usage_note: text("usage_note"),
            parts_of_speech,
            category_ids,
            qualifiers,
            regions,
        });
    }
    Ok(result)
}

pub(super) fn entry(connection: &Connection, entry_id: u32) -> Result<Value, RefinementError> {
    let entry = one(
        connection,
        "SELECT e.*, coalesce(r.revision,0) AS revision FROM lexical_entries AS e LEFT JOIN lexical_revisions AS r ON r.entry_id = e.id WHERE e.id = $1",
        &[&entry_id],
    )?;
    let senses = senses(connection, entry_id)?;
    let forms = rows(
        connection,
        "SELECT * FROM lexical_forms WHERE entry_id = $1 ORDER BY form_order LIMIT 32",
        &[&entry_id],
    )?;
    let relations = rows(
        connection,
        "SELECT * FROM lexical_relations WHERE entry_id = $1 ORDER BY relation_order LIMIT 32",
        &[&entry_id],
    )?;
    let evidence = rows(
        connection,
        "SELECT DISTINCT r.*, s.filename, s.attribution, s.license FROM lexical_source_references AS ref JOIN lexical_raw_records AS r ON r.snapshot_id = ref.snapshot_id AND r.record_id = ref.record_id JOIN lexical_source_snapshots AS s ON s.id = r.snapshot_id WHERE ref.entry_id = $1 ORDER BY r.snapshot_id, r.record_id LIMIT 32",
        &[&entry_id],
    )?;
    Ok(
        json!({"entry":entry,"senses":senses,"forms":forms,"relations":relations,"evidence":evidence}),
    )
}

pub(super) fn status(connection: &Connection) -> Result<Value, RefinementError> {
    let states = rows(
        connection,
        "SELECT state,count(*) AS count FROM lexical_refinement_jobs GROUP BY state ORDER BY state",
        &[],
    )?;
    let totals = one(
        connection,
        "SELECT (SELECT count(*) FROM lexical_entries) AS lexical_entries, (SELECT count(*) FROM lexical_raw_records) AS raw_records, (SELECT count(*) FROM lexical_refinement_jobs WHERE entry_id IS NOT NULL) AS eligible_jobs, (SELECT count(DISTINCT entry_id) FROM lexical_refinement_changes) AS refined_entries",
        &[],
    )?;
    Ok(json!({"available":true,"initialized":true,"states":states,"totals":totals}))
}

pub(super) fn history(
    connection: &Connection,
    request: HistoryRequest,
) -> Result<Value, RefinementError> {
    if request.view == HistoryView::Events {
        return event_history(connection, request);
    }
    if let Some(target) = request.target {
        return job_details(connection, &target);
    }
    if request.query.len() > 120 {
        return Err(invalid("history query exceeds 120 bytes"));
    }
    let limit = request.limit.clamp(1, MAX_HISTORY_PAGE_SIZE);
    let (scope, order, error_column) = match request.view {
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
        HistoryView::Events => return Err(invalid("event history must use event query")),
        HistoryView::Errors => (
            "(j.state IN ('failed','retry_scheduled') AND j.error IS NOT NULL) OR EXISTS (SELECT 1 FROM lexical_refinement_attempts AS a WHERE a.target = j.target AND a.state IN ('failed','retry_scheduled') AND a.error IS NOT NULL)",
            "coalesce((SELECT max(a.finished_at) FROM lexical_refinement_attempts AS a WHERE a.target = j.target AND a.state IN ('failed','retry_scheduled') AND a.error IS NOT NULL), j.updated_at) DESC, j.target ASC",
            "coalesce(CASE WHEN j.state IN ('failed','retry_scheduled') THEN j.error END, (SELECT a.error FROM lexical_refinement_attempts AS a WHERE a.target = j.target AND a.state IN ('failed','retry_scheduled') AND a.error IS NOT NULL ORDER BY a.attempt DESC LIMIT 1))",
        ),
    };
    let mut jobs = rows(
        connection,
        &format!(
            "SELECT j.target, j.entry_id, j.state, j.attempts, j.priority, e.simplified, e.traditional, {error_column} AS error FROM lexical_refinement_jobs AS j LEFT JOIN lexical_entries AS e ON e.id = j.entry_id WHERE ({scope}) AND ($1 = '' OR contains(j.target,$1) OR contains(e.simplified,$1) OR contains(e.traditional,$1)) AND ($2 IS NULL OR j.state = $2) ORDER BY {order} LIMIT $3 OFFSET $4"
        ),
        &[
            &request.query,
            &request.state,
            &(limit + 1),
            &request.offset,
        ],
    )?;
    let has_more = jobs.len() > limit as usize;
    jobs.truncate(limit as usize);
    Ok(json!({"jobs":jobs,"attempts":[],"changes":[],"events":[],"has_more":has_more}))
}

fn event_history(connection: &Connection, request: HistoryRequest) -> Result<Value, RefinementError> {
    if request.query.len() > 120 || request.state.as_ref().is_some_and(|stage| stage.len() > 64)
        || request.target.as_ref().is_some_and(|target| target.is_empty() || target.len() > 120) {
        return Err(invalid("invalid refinement event filter"));
    }
    let limit = request.limit.clamp(1, MAX_HISTORY_PAGE_SIZE);
    let mut events = rows(connection,
        "SELECT v.id,v.target,v.attempt,v.stage,v.payload,epoch_ms(v.created_at)::UBIGINT AS timestamp_ms,e.simplified AS headword FROM lexical_refinement_events AS v LEFT JOIN lexical_refinement_jobs AS j ON j.target = v.target LEFT JOIN lexical_entries AS e ON e.id = j.entry_id WHERE ($1 IS NULL OR v.target = $1) AND ($2 = '' OR contains(v.target,$2) OR contains(e.simplified,$2) OR contains(e.traditional,$2)) AND ($3 IS NULL OR v.stage = $3) ORDER BY v.id DESC LIMIT $4 OFFSET $5",
        &[&request.target, &request.query, &request.state, &(limit + 1), &request.offset])?;
    let has_more = events.len() > limit as usize;
    events.truncate(limit as usize);
    Ok(json!({"jobs":[],"attempts":[],"changes":[],"events":events,"has_more":has_more}))
}

fn job_details(connection: &Connection, target: &str) -> Result<Value, RefinementError> {
    if target.is_empty() || target.len() > 120 {
        return Err(invalid("invalid refinement target"));
    }
    let jobs = rows(
        connection,
        "SELECT j.*, e.simplified, e.traditional, e.pinyin FROM lexical_refinement_jobs AS j LEFT JOIN lexical_entries AS e ON e.id = j.entry_id WHERE j.target = $1",
        &[&target],
    )?;
    let attempts = rows(
        connection,
        "SELECT a.target,a.attempt,a.state,a.error,a.latency_ms,epoch_ms(a.started_at)::UBIGINT AS started_at_ms FROM lexical_refinement_attempts AS a WHERE a.target = $1 ORDER BY a.attempt DESC LIMIT 64",
        &[&target],
    )?;
    let changes = rows(
        connection,
        "SELECT c.id,c.target,c.entry_id,c.previous_revision,c.new_revision,c.attribution,c.changes FROM lexical_refinement_changes AS c WHERE c.target = $1 ORDER BY c.id DESC LIMIT 64",
        &[&target],
    )?;
    let events = rows(
        connection,
        "SELECT v.id,v.target,v.attempt,v.stage,v.payload,epoch_ms(v.created_at)::UBIGINT AS timestamp_ms,e.simplified AS headword FROM lexical_refinement_events AS v LEFT JOIN lexical_refinement_jobs AS j ON j.target = v.target LEFT JOIN lexical_entries AS e ON e.id = j.entry_id WHERE v.target = $1 ORDER BY v.id DESC LIMIT 128",
        &[&target],
    )?;
    Ok(json!({"jobs":jobs,"attempts":attempts,"changes":changes,"events":events,"has_more":false}))
}
