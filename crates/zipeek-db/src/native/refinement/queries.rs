use super::{Connection, invalid, one, rows};
use crate::refinement::{RefinementError, SenseRevision};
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
        "SELECT (SELECT count(*) FROM lexical_entries) AS lexical_entries, (SELECT count(*) FROM lexical_raw_records) AS raw_records, (SELECT count(*) FROM lexical_refinement_jobs) AS eligible_jobs, (SELECT count(DISTINCT entry_id) FROM lexical_refinement_changes) AS refined_entries",
        &[],
    )?;
    let rates = one(
        connection,
        "SELECT count(*) FILTER (WHERE finished_at >= current_timestamp - INTERVAL '1 minute') AS processed_per_minute, avg(latency_ms) AS mean_latency_ms, median(latency_ms) AS median_latency_ms, quantile_cont(latency_ms,0.95) AS p95_latency_ms, sum(CASE WHEN attempt > 1 THEN 1 ELSE 0 END) AS retries FROM lexical_refinement_attempts WHERE finished_at IS NOT NULL",
        &[],
    )?;
    let updates = one(
        connection,
        "SELECT count(*) AS updates_per_minute FROM lexical_refinement_changes WHERE created_at >= current_timestamp - INTERVAL '1 minute'",
        &[],
    )?;
    let active = rows(
        connection,
        "SELECT j.*, e.simplified, e.traditional, e.pinyin, (SELECT stage FROM lexical_refinement_events AS ev WHERE ev.target = j.target AND ev.attempt = j.attempts ORDER BY ev.id DESC LIMIT 1) AS stage, date_diff('millisecond',j.started_at,current_timestamp) AS elapsed_ms FROM lexical_refinement_jobs AS j LEFT JOIN lexical_entries AS e ON e.id = j.entry_id WHERE j.state = 'running' ORDER BY j.started_at LIMIT 32",
        &[],
    )?;
    let errors = rows(
        connection,
        "SELECT target,attempt,error,finished_at FROM lexical_refinement_attempts WHERE error IS NOT NULL ORDER BY finished_at DESC LIMIT 10",
        &[],
    )?;
    Ok(
        json!({"available":true,"initialized":true,"states":states,"totals":totals,"rates":rates,"updates":updates,"active":active,"recent_errors":errors,"estimated_remaining_ms":null}),
    )
}

pub(super) fn history(
    connection: &Connection,
    query: &str,
    state: Option<&str>,
    limit: u32,
    offset: u32,
) -> Result<Value, RefinementError> {
    if query.len() > 120 {
        return Err(invalid("history query exceeds 120 bytes"));
    }
    let state = state.map(str::to_owned);
    let filter = "FROM lexical_refinement_jobs AS j LEFT JOIN lexical_entries AS e ON e.id = j.entry_id WHERE j.attempts > 0 AND ($1 = '' OR contains(j.target,$1) OR contains(e.simplified,$1) OR contains(e.traditional,$1)) AND ($2 IS NULL OR j.state = $2) ORDER BY j.updated_at DESC, j.target ASC LIMIT $3 OFFSET $4";
    let mut jobs = rows(
        connection,
        &format!("SELECT j.*, e.simplified, e.traditional, e.pinyin {filter}"),
        &[&query, &state, &(limit + 1), &offset],
    )?;
    let has_more = jobs.len() > limit as usize;
    jobs.truncate(limit as usize);
    let page = format!("WITH selected AS (SELECT j.target {filter})");
    let attempts = rows(
        connection,
        &format!(
            "{page} SELECT a.* FROM lexical_refinement_attempts AS a JOIN selected ON selected.target = a.target ORDER BY a.started_at DESC, a.target ASC, a.attempt DESC LIMIT 64"
        ),
        &[&query, &state, &limit, &offset],
    )?;
    let changes = rows(
        connection,
        &format!(
            "{page} SELECT c.id,c.target,c.entry_id,c.previous_revision,c.new_revision,c.attribution,c.changes FROM lexical_refinement_changes AS c JOIN selected ON selected.target = c.target ORDER BY c.id DESC LIMIT 64"
        ),
        &[&query, &state, &limit, &offset],
    )?;
    let events = rows(
        connection,
        &format!(
            "{page} SELECT v.* FROM lexical_refinement_events AS v JOIN selected ON selected.target = v.target ORDER BY v.id DESC LIMIT 128"
        ),
        &[&query, &state, &limit, &offset],
    )?;
    Ok(
        json!({"jobs":jobs,"attempts":attempts,"changes":changes,"events":events,"has_more":has_more}),
    )
}
