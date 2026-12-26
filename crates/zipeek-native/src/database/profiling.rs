use super::diagnostics_log::DiagnosticsLog;
use serde_json::{Value, json};
use std::{path::Path, time::Instant};
use zipeek_db::native::*;
use zipeek_db::resource_settings::*;

#[derive(Default)]
pub struct QueryDiagnostics {
    pub profile: bool,
    pub trace: bool,
    mode: SearchPlanMode,
    log: Option<DiagnosticsLog>,
}

impl QueryDiagnostics {
    pub fn new(settings: DatabaseResourceSettings, directory: &Path) -> Self {
        let log = if settings.profile
            || settings.trace
            || settings.search_plan_mode != SearchPlanMode::Normal
        {
            match DiagnosticsLog::open(directory) {
                Ok(log) => Some(log),
                Err(error) => {
                    eprintln!("WARN Cannot open DuckDB diagnostic log: {error}");
                    None
                }
            }
        } else {
            None
        };
        Self {
            profile: settings.profile,
            trace: settings.trace,
            mode: settings.search_plan_mode,
            log,
        }
    }

    pub fn mode_for(&self, sql: &str, parameters: &[Value]) -> SearchPlanMode {
        if !parameters.is_empty()
            && (sql.contains("match_bm25")
                || sql.contains("contains(k.simplified,")
                || sql.contains("contains(k.pinyin_plain,")
                || sql.contains("k.pinyin_sequence"))
        {
            self.mode
        } else {
            SearchPlanMode::Normal
        }
    }

    pub fn record(&mut self, event: &Value) -> Result<(), String> {
        self.log
            .as_mut()
            .ok_or("DuckDB diagnostic log unavailable")?
            .record(event)
    }

    pub fn record_lifecycle(&mut self, event: &Value) {
        if self.log.is_some() {
            self.record_best_effort(event);
        }
    }

    pub fn record_best_effort(&mut self, event: &Value) {
        if let Err(error) = self.record(event) {
            eprintln!("WARN {error}");
        }
    }
}

pub fn estimated_plan(
    connection: &Connection,
    sql: &str,
    parameters: QueryParameters<'_>,
) -> Result<Vec<Value>, String> {
    let statement = format!("EXPLAIN (FORMAT JSON) {sql}");
    let mut result = connection
        .query(&statement, parameters.into_driver())
        .map_err(|error| error.to_string())?;
    let mut plans = Vec::new();
    while let Some(chunk) = result.next_chunk().map_err(|error| error.to_string())? {
        let keys = chunk
            .get_vector_at::<String>(0)
            .map_err(|error| error.to_string())?;
        let values = chunk
            .get_vector_at::<String>(1)
            .map_err(|error| error.to_string())?;
        let key_reader = keys.reader().map_err(|error| error.to_string())?;
        let value_reader = values.reader().map_err(|error| error.to_string())?;
        for (key, value) in key_reader.iter().zip(value_reader.iter()) {
            let key = key.ok_or("Null EXPLAIN plan key")?;
            let value = value.ok_or("Null EXPLAIN plan value")?;
            let plan: Value =
                serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_owned()));
            plans.push(json!({"key": key, "plan": plan}));
        }
    }
    if plans.is_empty() {
        return Err("DuckDB EXPLAIN returned no plan".into());
    }
    Ok(plans)
}

pub fn explain_and_record(
    diagnostics: &mut QueryDiagnostics,
    connection: &Connection,
    timer: &QueryTimer,
    query: &str,
    parameters: QueryParameters<'_>,
    mode: SearchPlanMode,
) -> Result<(), String> {
    let started = Instant::now();
    let plan = estimated_plan(connection, query, parameters);
    let planning_us = started.elapsed().as_micros();
    let event = match &plan {
        Ok(plans) => json!({"event": "estimated_plan", "query_id": timer.id(),
            "fingerprint": format!("{:016x}", timer.fingerprint()), "planning_us": planning_us,
            "mode": mode, "plans": plans}),
        Err(error) => json!({"event": "estimated_plan_failed", "query_id": timer.id(),
            "fingerprint": format!("{:016x}", timer.fingerprint()), "planning_us": planning_us,
            "mode": mode, "error": error}),
    };
    diagnostics.record(&event)?;
    if plan.is_ok() {
        eprintln!(
            "DEBUG DuckDB estimated plan saved query_id={} planning_us={planning_us} mode={}",
            timer.id(),
            mode.value()
        );
    }
    plan.map(|_| ())
}

pub fn enable(connection: &Connection) -> Result<(), String> {
    connection
        .execute("SET enable_profiling = 'json'", Parameters::None)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

pub fn configure_dictionary(connection: &Connection, enabled: bool) {
    if !enabled {
        return;
    }
    match enable(connection) {
        Ok(()) => eprintln!(
            "INFO DuckDB dictionary JSON profiling enabled; console profiles and query replay records may contain search terms and SQL literals"
        ),
        Err(error) => eprintln!("WARN Cannot enable DuckDB dictionary JSON profiling: {error}"),
    }
}

pub fn record_request(timer: &QueryTimer, sql: &str, parameters: &[Value]) {
    eprintln!(
        "DEBUG DuckDB query replay {}",
        json!({
            "query_id": timer.id(),
            "fingerprint": format!("{:016x}", timer.fingerprint()),
            "sql": sql,
            "parameters": parameters,
        }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::{connections::memory_connection, query::execute_queued_json};
    use serde_json::{Value, json};
    use std::{
        env, fs,
        process::id,
        time::{Instant, SystemTime, UNIX_EPOCH},
    };
    use zipeek_db::native::Parameters;
    use zipeek_db::resource_settings::*;

    #[test]
    fn explain_then_execute_survives_unavailable_diagnostic_log() {
        let connection = memory_connection(None).unwrap();
        let mut diagnostics = QueryDiagnostics {
            mode: SearchPlanMode::ExplainThenExecute,
            ..QueryDiagnostics::default()
        };
        let sql = "SELECT k.simplified FROM (VALUES ('word')) AS k(simplified) WHERE contains(k.simplified, ?)";
        let rows = execute_queued_json(
            &connection,
            sql,
            &[json!("word")],
            Instant::now(),
            &mut diagnostics,
        )
        .unwrap();
        assert_eq!(rows[0]["simplified"], "word");
        diagnostics.mode = SearchPlanMode::ExplainOnly;
        assert!(
            execute_queued_json(
                &connection,
                sql,
                &[json!("word")],
                Instant::now(),
                &mut diagnostics,
            )
            .is_err()
        );
    }

    #[test]
    fn estimated_search_plan_is_persisted_without_running_the_select() {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = env::temp_dir().join(format!("zipeek-explain-{}-{timestamp}", id()));
        let connection = memory_connection(None).unwrap();
        connection
            .execute(
                "CREATE TABLE word_search_keys (simplified VARCHAR)",
                Parameters::None,
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO word_search_keys VALUES ('神圣')",
                Parameters::None,
            )
            .unwrap();
        connection
            .execute("SET enable_external_access = false", Parameters::None)
            .unwrap();
        connection
            .execute("SET lock_configuration = true", Parameters::None)
            .unwrap();
        let mut settings = DatabaseResourceSettings::defaults(false);
        settings.search_plan_mode = SearchPlanMode::ExplainOnly;
        let mut diagnostics = QueryDiagnostics::new(settings, &directory);
        let sql = "SELECT error(k.simplified) AS value FROM word_search_keys AS k WHERE contains(k.simplified, ?)";
        let parameters = [json!("神")];
        assert!(
            execute_queued_json(
                &connection,
                sql,
                &parameters,
                Instant::now(),
                &mut diagnostics
            )
            .unwrap_err()
            .contains("Search execution skipped in Explain only mode")
        );
        let rows = execute_queued_json(
            &connection,
            "SELECT ? AS value",
            &[json!("ordinary lookup")],
            Instant::now(),
            &mut diagnostics,
        )
        .unwrap();
        assert_eq!(rows[0]["value"], json!("ordinary lookup"));
        assert_eq!(
            diagnostics.mode_for(
                "SELECT match_bm25(word_id, 'language') FROM word_search_documents",
                &[]
            ),
            SearchPlanMode::Normal
        );
        drop(diagnostics);
        let path = fs::read_dir(&directory)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let events: Vec<Value> = fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(events.len(), 3);
        assert_eq!(events[0]["event"], "request");
        assert_eq!(events[0]["parameters"], json!(["神"]));
        assert_eq!(events[1]["event"], "estimated_plan");
        assert_eq!(events[1]["query_id"], events[0]["query_id"]);
        assert!(!events[1]["plans"].as_array().unwrap().is_empty());
        assert_eq!(events[2]["outcome"], "execution_skipped");
        assert_eq!(events[2]["execute_us"], 0);
        assert_eq!(events[2]["chunks"], 0);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn explain_then_execute_persists_plan_before_running() {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = env::temp_dir().join(format!("zipeek-execute-{}-{timestamp}", id()));
        let connection = memory_connection(None).unwrap();
        connection
            .execute(
                "CREATE TABLE word_search_keys (simplified VARCHAR)",
                Parameters::None,
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO word_search_keys VALUES ('神圣')",
                Parameters::None,
            )
            .unwrap();
        let mut settings = DatabaseResourceSettings::defaults(false);
        settings.search_plan_mode = SearchPlanMode::ExplainThenExecute;
        let mut diagnostics = QueryDiagnostics::new(settings, &directory);
        let rows = execute_queued_json(
            &connection,
            "SELECT k.simplified FROM word_search_keys AS k WHERE contains(k.simplified, ?)",
            &[json!("神")],
            Instant::now(),
            &mut diagnostics,
        )
        .unwrap();
        assert_eq!(rows[0]["simplified"], "神圣");
        drop(diagnostics);
        let path = fs::read_dir(&directory)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let events: Vec<Value> = fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(events.len(), 4);
        assert_eq!(events[1]["event"], "estimated_plan");
        assert_eq!(events[2]["event"], "execution_started");
        assert_eq!(events[3]["outcome"], "ok");
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn profiling_preserves_locked_external_access_and_bound_queries() {
        let connection = memory_connection(None).unwrap();
        connection
            .execute("SET enable_external_access = false", Parameters::None)
            .unwrap();
        enable(&connection).unwrap();
        connection
            .execute("SET lock_configuration = true", Parameters::None)
            .unwrap();
        let rows = execute_queued_json(
            &connection,
            "SELECT current_setting('enable_profiling') AS profile, current_setting('enable_external_access') AS external_access, current_setting('lock_configuration') AS locked, ? AS value",
            &[json!("神圣")],
            Instant::now(),
            &mut QueryDiagnostics { profile: true, ..QueryDiagnostics::default() },
        )
        .unwrap();
        assert_eq!(
            rows[0]["profile"].as_str().unwrap().to_ascii_lowercase(),
            "json",
        );
        assert_eq!(rows[0]["external_access"], json!(false));
        assert_eq!(rows[0]["locked"], json!(true));
        assert_eq!(rows[0]["value"], json!("神圣"));
        assert!(
            connection
                .execute("SET enable_external_access = true", Parameters::None)
                .is_err()
        );
    }
}
