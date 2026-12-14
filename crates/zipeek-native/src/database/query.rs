use super::lifecycle::QueryControl;
use super::profiling::{QueryDiagnostics, explain_and_record, record_request};
use serde_json::{Value, json};
use std::{fs::File, io::BufWriter, time::Instant};
use zipeek_db::native::{Connection, Parameters, QueryParameters, QueryPhases, QueryTimer, owned_parameters};
use zipeek_db::query_export::{MAX_NATIVE_QUERY_EXPORT_BYTES, QueryExportWriter, QueryFileRequest};
use zipeek_db::resource_settings::SearchPlanMode;


fn semicolons_are_literal(sql: &str) -> bool {
    if !sql.contains(';') {
        return true;
    }
    let mut quote = None;
    let mut chars = sql.chars().peekable();
    while let Some(ch) = chars.next() {
        if let Some(delimiter) = quote {
            if ch == '\\' {
                return false;
            }
            if ch == delimiter {
                if chars.peek() == Some(&delimiter) {
                    chars.next();
                } else {
                    quote = None;
                }
            } else if ch == ';' && delimiter != '\'' {
                return false;
            }
        } else {
            match ch {
                '\'' | '"' => quote = Some(ch),
                ';' | '$' | '\\' => return false,
                '-' if chars.peek() == Some(&'-') => return false,
                '/' if chars.peek() == Some(&'*') => return false,
                _ => {}
            }
        }
    }
    quote.is_none()
}

pub fn read_only_query(sql: &str) -> Result<(), String> {
    let sql = sql.trim();
    let lower = sql.to_ascii_lowercase();
    if !(lower.starts_with("select ")
        || lower.starts_with("select\n")
        || lower.starts_with("with ")
        || lower.starts_with("with\n"))
        || !semicolons_are_literal(sql)
        || lower.contains("read_csv")
        || lower.contains("read_parquet")
        || lower.contains("read_text")
        || lower.contains("read_json")
        || lower.contains("httpfs")
        || lower.contains("pragma_") && !lower.contains("pragma_database_size()")
    {
        return Err("Only read-only dictionary SELECT queries are accepted".into());
    }
    Ok(())
}

pub fn execute_json(
    connection: &Connection,
    sql: &str,
    parameters: &[Value],
) -> Result<Vec<Value>, String> {
    execute_json_timed(connection, sql, parameters, None, None, &mut QueryDiagnostics::default())
}

pub fn execute_queued_json(
    connection: &Connection,
    sql: &str,
    parameters: &[Value],
    queued_at: Instant,
    diagnostics: &mut QueryDiagnostics,
) -> Result<Vec<Value>, String> {
    execute_json_timed(connection, sql, parameters, Some(queued_at), None, diagnostics)
}

pub fn execute_interactive_json(
    connection: &Connection,
    sql: &str,
    parameters: &[Value],
    control: &QueryControl,
    diagnostics: &mut QueryDiagnostics,
) -> Result<Vec<Value>, String> {
    execute_json_timed(connection, sql, parameters, Some(control.queued_at()), Some(control), diagnostics)
}

fn check_control(control: Option<&QueryControl>) -> Result<(), String> {
    if let Some(control) = control {
        control.check().map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn execute_json_timed(
    connection: &Connection,
    sql: &str,
    parameters: &[Value],
    queued_at: Option<Instant>,
    control: Option<&QueryControl>,
    diagnostics: &mut QueryDiagnostics,
) -> Result<Vec<Value>, String> {
    check_control(control)?;
    read_only_query(sql)?;
    let mode = diagnostics.mode_for(sql, parameters);
    let profile = diagnostics.profile;
    let trace = diagnostics.trace;
    let capture = profile || trace || mode != SearchPlanMode::Normal;
    let started = Instant::now();
    let queue_wait = queued_at.map(|queued| queued.elapsed());
    let operation = if sql.contains("match_bm25") {
        "native.dictionary.fts"
    } else if sql.contains("word_search_keys") {
        "native.dictionary.search"
    } else if sql.contains("material_member_lookup") {
        "native.material.lookup"
    } else {
        "native.query"
    };
    let mut timer = QueryTimer::with_queue_wait(
        operation,
        sql,
        queue_wait,
        capture,
    );
    let mut phases = QueryPhases::default();
    let mut execution_skipped = mode != SearchPlanMode::Normal;
    let mut explain_only_complete = false;
    let outcome = (|| -> Result<Vec<Value>, String> {
        let started = Instant::now();
        let owned = owned_parameters(parameters);
        phases.prepare = started.elapsed();
        let owned = owned?;
        let borrowed: Vec<_> = owned.iter().map(|value| value.as_ref()).collect();
        let bindings = QueryParameters::new(&borrowed);
        let query = format!("SELECT to_json(row_value)::VARCHAR FROM ({sql}) AS row_value");
        phases.prepare = started.elapsed();
        if profile {
            record_request(&timer, &query, parameters);
        }
        if capture {
            let mut event = json!({"event": "request", "operation": operation,
                "query_id": timer.id(), "fingerprint": format!("{:016x}", timer.fingerprint()),
                "queue_ms": queue_wait.map(|duration| duration.as_millis()), "mode": mode});
            if let Some(control) = control {
                event["request_id"] = json!(control.id());
            }
            if profile || mode != SearchPlanMode::Normal {
                event["sql"] = json!(query);
                event["parameters"] = json!(parameters);
            }
            if mode == SearchPlanMode::ExplainOnly {
                diagnostics.record(&event)?;
            } else {
                diagnostics.record_best_effort(&event);
            }
        }
        check_control(control)?;
        if mode != SearchPlanMode::Normal {
            let planning_started = Instant::now();
            let explained = explain_and_record(diagnostics, connection, &timer, &query, bindings, mode);
            phases.plan = planning_started.elapsed();
            check_control(control)?;
            if mode == SearchPlanMode::ExplainOnly {
                explained?;
                explain_only_complete = true;
                return Err("Search execution skipped in Explain only mode. Estimated plan saved in logs/duckdb. Disable Explain only and restart to run searches.".into());
            }
            if let Err(error) = explained {
                eprintln!("WARN DuckDB estimated plan unavailable: {error}");
            }
            diagnostics.record_best_effort(&json!({"event": "execution_started", "query_id": timer.id(),
                "fingerprint": format!("{:016x}", timer.fingerprint())}));
            execution_skipped = false;
        }

        check_control(control)?;
        let started = Instant::now();
        let result = connection.query(&query, bindings.into_driver());
        phases.execute = started.elapsed();
        let mut result = result.map_err(|error| error.to_string())?;
        let mut rows = Vec::new();
        loop {
            check_control(control)?;
            let started = Instant::now();
            let chunk = result.next_chunk();
            phases.fetch += started.elapsed();
            check_control(control)?;
            let Some(chunk) = chunk.map_err(|error| error.to_string())? else {
                break;
            };
            phases.chunks += 1;
            let started = Instant::now();
            let decoded = (|| -> Result<(), String> {
                let vector = chunk
                    .get_vector_at::<String>(0)
                    .map_err(|error| error.to_string())?;
                let reader = vector.reader().map_err(|error| error.to_string())?;
                for item in reader.iter() {
                    let json = item.ok_or("Null dictionary JSON row")?;
                    phases.json_bytes = phases.json_bytes.saturating_add(json.len());
                    rows.push(serde_json::from_str(json).map_err(|error| error.to_string())?);
                    if rows.len() > 25_000 {
                        return Err("Dictionary result exceeded 25,000 rows".into());
                    }
                }
                Ok(())
            })();
            phases.decode += started.elapsed();
            decoded?;
        }
        check_control(control)?;
        Ok(rows)
    })();
    let stop = control.and_then(QueryControl::stop_reason);
    if capture {
        let mut event = json!({
            "event": "completion", "query_id": timer.id(),
            "fingerprint": format!("{:016x}", timer.fingerprint()),
            "operation": operation, "queue_ms": queue_wait.map(|duration| duration.as_millis()),
            "elapsed_ms": started.elapsed().as_millis(),
            "prepare_us": phases.prepare.as_micros(), "planning_us": phases.plan.as_micros(),
            "execute_us": phases.execute.as_micros(), "fetch_us": phases.fetch.as_micros(),
            "decode_us": phases.decode.as_micros(), "chunks": phases.chunks, "json_bytes": phases.json_bytes,
            "execution_skipped": execution_skipped,
            "returned_rows": outcome.as_ref().ok().map(Vec::len),
            "error": if explain_only_complete || stop.is_some() { None } else { outcome.as_ref().err() },
            "outcome": if let Some(reason) = stop { reason.label() } else if explain_only_complete { "execution_skipped" } else if outcome.is_ok() { "ok" } else { "failed" },
        });
        if let Some(control) = control {
            event["request_id"] = json!(control.id());
        }
        diagnostics.record_best_effort(&event);
    }
    timer.record_phases(phases);
    match &outcome {
        _ if stop.is_some() => {
            if let Some(reason) = stop {
                timer.stop(reason);
            }
        }
        _ if explain_only_complete => timer.skip(),
        Ok(rows) => timer.complete(rows.len()),
        Err(error) if capture => eprintln!("WARN DuckDB query failure query_id={} error={error}", timer.id()),
        Err(_) => {}
    }
    outcome
}

pub fn export_query_file(
    connection: &Connection,
    request: QueryFileRequest,
    file: File,
) -> Result<(), String> {
    let statement = request.statement().map_err(|error| error.to_string())?;
    read_only_query(statement)?;
    let query = format!("SELECT to_json(row_value)::VARCHAR FROM ({statement}) AS row_value");
    let mut result = connection
        .query(&query, Parameters::None)
        .map_err(|error| error.to_string())?;
    let mut writer = QueryExportWriter::new(
        BufWriter::new(file),
        request.format,
        request.columns,
        MAX_NATIVE_QUERY_EXPORT_BYTES,
    )
    .map_err(|error| error.to_string())?;
    while let Some(chunk) = result.next_chunk().map_err(|error| error.to_string())? {
        let vector = chunk
            .get_vector_at::<String>(0)
            .map_err(|error| error.to_string())?;
        let reader = vector.reader().map_err(|error| error.to_string())?;
        for item in reader.iter() {
            let json = item.ok_or("Null dictionary JSON row")?;
            let row = serde_json::from_str(json).map_err(|error| error.to_string())?;
            writer.write_row(&row).map_err(|error| error.to_string())?;
        }
    }
    let writer = writer.finish().map_err(|error| error.to_string())?;
    writer
        .get_ref()
        .sync_all()
        .map_err(|error| error.to_string())
}
