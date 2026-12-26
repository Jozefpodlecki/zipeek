use serde::Serialize;
use serde_json::{Value, from_str};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use tauri::{AppHandle, Manager, command};
use tokio::task::spawn_blocking;

const MAX_BYTES: u64 = 128 * 1024;
const MAX_RECORDS: usize = 200;

#[derive(Serialize)]
pub struct LogSnapshot {
    directory: String,
    filename: Option<String>,
    records: Vec<LogRecord>,
    truncated: bool,
    notice: Option<String>,
}

#[derive(Serialize)]
struct LogRecord {
    timestamp: String,
    level: String,
    target: String,
    message: String,
    fields: String,
}

fn is_application_log(name: &str) -> bool {
    if name == "app.log" {
        return true;
    }
    let Some(date) = name.strip_prefix("app.log.") else {
        return false;
    };
    date.len() == 10
        && date.bytes().enumerate().all(|(index, byte)| {
            if index == 4 || index == 7 {
                byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        })
}

fn parse_record(line: &str) -> LogRecord {
    let Ok(value) = from_str::<Value>(line) else {
        return LogRecord {
            timestamp: String::new(),
            level: "UNKNOWN".into(),
            target: String::new(),
            message: line.to_owned(),
            fields: String::new(),
        };
    };
    let text = |name: &str| {
        value
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let fields = value.get("fields");
    let message = fields
        .and_then(|value| value.get("message").or_else(|| value.get("event")))
        .and_then(Value::as_str)
        .unwrap_or("Diagnostic event")
        .to_owned();
    LogRecord {
        timestamp: text("timestamp"),
        level: text("level"),
        target: text("target"),
        message,
        fields: fields.map(Value::to_string).unwrap_or_default(),
    }
}

fn snapshot(directory: &Path) -> Result<LogSnapshot, String> {
    let mut snapshot = LogSnapshot {
        directory: directory.display().to_string(),
        filename: None,
        records: Vec::new(),
        truncated: false,
        notice: None,
    };
    if !directory.exists() {
        snapshot.notice = Some("No default desktop log directory exists yet.".into());
        return Ok(snapshot);
    }
    let mut newest = None;
    for entry in fs::read_dir(directory).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        if !entry
            .file_type()
            .map_err(|error| error.to_string())?
            .is_file()
        {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_application_log(&name) {
            continue;
        }
        let modified = entry
            .metadata()
            .and_then(|value| value.modified())
            .map_err(|error| error.to_string())?;
        if newest.as_ref().is_none_or(|(time, _, _)| modified > *time) {
            newest = Some((modified, name, entry.path()));
        }
    }
    let Some((_, name, path)) = newest else {
        snapshot.notice = Some("No default app.log files found. A custom ZIPEEK_LOG_FILE destination is not included in this viewer.".into());
        return Ok(snapshot);
    };
    let mut file = File::open(path).map_err(|error| error.to_string())?;
    let size = file.metadata().map_err(|error| error.to_string())?.len();
    let start = size.saturating_sub(MAX_BYTES);
    file.seek(SeekFrom::Start(start))
        .map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    let text = String::from_utf8_lossy(&bytes);
    let text = if start > 0 {
        text.split_once('\n').map_or("", |(_, remaining)| remaining)
    } else {
        text.as_ref()
    };
    let complete = text.rsplit_once('\n').map_or("", |(complete, _)| complete);
    let lines: Vec<_> = complete
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    snapshot.truncated = start > 0 || lines.len() > MAX_RECORDS;
    snapshot.filename = Some(name);
    snapshot.records = lines
        .into_iter()
        .rev()
        .take(MAX_RECORDS)
        .map(parse_record)
        .collect();
    Ok(snapshot)
}

#[command]
pub async fn diagnostic_logs(app: AppHandle) -> Result<LogSnapshot, String> {
    let directory = app
        .path()
        .app_local_data_dir()
        .map_err(|error| error.to_string())?
        .join("logs");
    spawn_blocking(move || snapshot(&directory))
        .await
        .map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restricts_log_names_and_extracts_structured_fields() {
        assert!(is_application_log("app.log.2026-12-12"));
        assert!(is_application_log("app.log"));
        assert!(!is_application_log("private.log"));
        assert!(!is_application_log("app.log.backup"));
        let record = parse_record(
            r#"{"level":"WARN","target":"zipeek_native::refinement","fields":{"event":"job_failed","attempt":2}}"#,
        );
        assert_eq!(record.level, "WARN");
        assert_eq!(record.message, "job_failed");
        assert!(record.fields.contains("attempt"));
    }
}
