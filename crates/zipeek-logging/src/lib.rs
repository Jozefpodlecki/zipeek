use std::result;
mod service;
pub use service::{AiService, init_service};
use std::{
    env,
    error::Error,
    fs::{self, OpenOptions},
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process,
    time::{SystemTime, UNIX_EPOCH},
};

use tracing_appender::{
    non_blocking::{NonBlockingBuilder, WorkerGuard},
    rolling::{RollingFileAppender, Rotation},
};
use tracing_subscriber::{EnvFilter, Layer, layer::SubscriberExt, util::SubscriberInitExt};

type Result<T> = result::Result<T, Box<dyn Error + Send + Sync>>;

pub struct LoggingGuard {
    _file_guard: Option<WorkerGuard>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FileFormat {
    Text,
    Json,
}

impl FileFormat {
    fn parse(value: Option<&str>) -> Result<Self> {
        match value {
            None | Some("text") => Ok(Self::Text),
            Some("json") => Ok(Self::Json),
            _ => Err(invalid("ZIPEEK_LOG_FORMAT must be text or json").into()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FileRotation {
    Never,
    Hourly,
    Daily,
}

impl FileRotation {
    fn parse(value: Option<&str>) -> Result<Self> {
        match value {
            None | Some("never") => Ok(Self::Never),
            Some("hourly") => Ok(Self::Hourly),
            Some("daily") => Ok(Self::Daily),
            _ => Err(invalid("ZIPEEK_LOG_ROTATION must be never, hourly or daily").into()),
        }
    }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn optional_text(name: &str) -> Result<Option<String>> {
    match env::var(name) {
        Ok(value) if !value.trim().is_empty() => Ok(Some(value)),
        Ok(_) => {
            Err(io::Error::new(io::ErrorKind::InvalidInput, format!("{name} is empty")).into())
        }
        Err(env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn file_writer(path: &Path, rotation: FileRotation) -> Result<Box<dyn Write + Send>> {
    file_writer_with_retention(path, rotation, None)
}

fn file_writer_with_retention(
    path: &Path,
    rotation: FileRotation,
    retention: Option<usize>,
) -> Result<Box<dyn Write + Send>> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| invalid("ZIPEEK_LOG_FILE requires a filename"))?;
    fs::create_dir_all(parent)?;
    if rotation == FileRotation::Never {
        return Ok(Box::new(
            OpenOptions::new().create(true).append(true).open(path)?,
        ));
    }
    let prefix = name
        .to_str()
        .ok_or_else(|| invalid("Rotating log filename must be UTF-8"))?;
    let rotation = match rotation {
        FileRotation::Hourly => Rotation::HOURLY,
        FileRotation::Daily => Rotation::DAILY,
        FileRotation::Never => Rotation::NEVER,
    };
    let builder = RollingFileAppender::builder()
        .rotation(rotation)
        .filename_prefix(prefix);
    let builder = match retention {
        Some(count) => builder.max_log_files(count),
        None => builder,
    };
    let writer = builder.build(parent)?;
    Ok(Box::new(writer))
}

fn per_run_enabled(value: Option<&str>) -> Result<bool> {
    match value {
        None | Some("false") => Ok(false),
        Some("true") => Ok(true),
        _ => Err(invalid("ZIPEEK_LOG_PER_RUN must be true or false").into()),
    }
}

fn per_run_path(path: &Path, timestamp: SystemTime, process_id: u32) -> Result<PathBuf> {
    let stem = path
        .file_stem()
        .ok_or_else(|| invalid("ZIPEEK_LOG_FILE requires a filename"))?;
    let elapsed = timestamp.duration_since(UNIX_EPOCH)?;
    let mut name = stem.to_os_string();
    name.push(format!(
        "-{}.{:09}-{process_id}",
        elapsed.as_secs(),
        elapsed.subsec_nanos()
    ));
    if let Some(extension) = path.extension() {
        name.push(".");
        name.push(extension);
    }
    Ok(path.with_file_name(name))
}

fn exclusive_file_writer(path: &Path) -> Result<Box<dyn Write + Send>> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    Ok(Box::new(
        OpenOptions::new().write(true).create_new(true).open(path)?,
    ))
}

#[must_use = "keep the logging guard alive until shutdown to flush the file writer"]
pub fn init(default_filter: &str) -> Result<LoggingGuard> {
    init_with_default_file(default_filter, None)
}

pub fn init_with_default_file(
    default_filter: &str,
    default_file: Option<&Path>,
) -> Result<LoggingGuard> {
    let console_filter = optional_text("RUST_LOG")?.unwrap_or_else(|| default_filter.to_owned());
    let console = tracing_subscriber::fmt::layer()
        .with_writer(io::stderr)
        .with_ansi(io::stderr().is_terminal())
        .with_filter(EnvFilter::try_new(&console_filter)?);
    let registry = tracing_subscriber::registry().with(console);
    let configured_path = env::var_os("ZIPEEK_LOG_FILE");
    let using_default = configured_path.is_none() && default_file.is_some();
    let Some(path) =
        configured_path.or_else(|| default_file.map(|path| path.as_os_str().to_owned()))
    else {
        registry.try_init()?;
        return Ok(LoggingGuard { _file_guard: None });
    };
    if path.is_empty() {
        return Err(invalid("ZIPEEK_LOG_FILE is empty").into());
    }
    let path = PathBuf::from(path);
    let format = FileFormat::parse(
        optional_text("ZIPEEK_LOG_FORMAT")?
            .as_deref()
            .or(using_default.then_some("json")),
    )?;
    let rotation = FileRotation::parse(
        optional_text("ZIPEEK_LOG_ROTATION")?
            .as_deref()
            .or(using_default.then_some("daily")),
    )?;
    let file_filter =
        EnvFilter::try_new(optional_text("ZIPEEK_LOG_FILTER")?.unwrap_or(console_filter))?;
    let per_run = per_run_enabled(optional_text("ZIPEEK_LOG_PER_RUN")?.as_deref())?;
    let (path, sink) = if per_run {
        if rotation != FileRotation::Never {
            return Err(invalid("ZIPEEK_LOG_PER_RUN requires ZIPEEK_LOG_ROTATION=never").into());
        }
        let path = per_run_path(&path, SystemTime::now(), process::id())?;
        let sink = exclusive_file_writer(&path)?;
        (path, sink)
    } else {
        let sink = if using_default {
            file_writer_with_retention(&path, rotation, Some(14))?
        } else {
            file_writer(&path, rotation)?
        };
        (path, sink)
    };
    let (writer, guard) = NonBlockingBuilder::default()
        .buffered_lines_limit(8192)
        .lossy(false)
        .finish(sink);
    match format {
        FileFormat::Text => registry
            .with(
                tracing_subscriber::fmt::layer()
                    .with_writer(writer)
                    .with_ansi(false)
                    .with_filter(file_filter),
            )
            .try_init()?,
        FileFormat::Json => registry
            .with(
                tracing_subscriber::fmt::layer()
                    .json()
                    .with_writer(writer)
                    .with_ansi(false)
                    .with_filter(file_filter),
            )
            .try_init()?,
    }
    if per_run {
        eprintln!("Run log: {}", path.display());
    }
    Ok(LoggingGuard {
        _file_guard: Some(guard),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn daily_retention_prunes_only_matching_service_files() {
        let root = env::temp_dir().join(format!(
            "zipeek-log-retention-{}-{}",
            process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        for day in 1..=20 {
            fs::write(
                root.join(format!("speech.jsonl.2000-01-{day:02}")),
                b"old\n",
            )
            .unwrap();
        }
        let other = root.join("image.jsonl.2000-01-01");
        fs::write(&other, b"other service\n").unwrap();
        let mut writer =
            file_writer_with_retention(&root.join("speech.jsonl"), FileRotation::Daily, Some(14))
                .unwrap();
        writer.write_all(b"current\n").unwrap();
        writer.flush().unwrap();
        drop(writer);
        let count = fs::read_dir(&root)
            .unwrap()
            .map(|entry| entry.unwrap())
            .filter(|entry| {
                entry
                    .file_name()
                    .to_str()
                    .unwrap()
                    .starts_with("speech.jsonl.")
            })
            .count();
        assert!(count <= 14);
        assert_eq!(fs::read(&other).unwrap(), b"other service\n");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn invalid_formats_and_rotations_are_rejected() {
        assert_eq!(FileFormat::parse(None).unwrap(), FileFormat::Text);
        assert_eq!(FileFormat::parse(Some("json")).unwrap(), FileFormat::Json);
        assert!(FileFormat::parse(Some("xml")).is_err());
        assert_eq!(FileRotation::parse(None).unwrap(), FileRotation::Never);
        assert!(FileRotation::parse(Some("weekly")).is_err());
    }

    #[test]
    fn per_run_path_preserves_extension_and_uses_timestamp_and_pid() {
        let timestamp = UNIX_EPOCH + Duration::new(123, 400);
        let path = Path::new("target/logs/refinement/refinement.log");
        assert_eq!(
            per_run_path(path, timestamp, 42).unwrap(),
            PathBuf::from("target/logs/refinement/refinement-123.000000400-42.log"),
        );
        assert_ne!(
            per_run_path(path, timestamp, 42).unwrap(),
            per_run_path(path, timestamp, 43).unwrap()
        );
        assert!(!per_run_enabled(None).unwrap());
        assert!(per_run_enabled(Some("true")).unwrap());
        assert!(per_run_enabled(Some("yes")).is_err());
    }

    #[test]
    fn per_run_file_cannot_overwrite_existing_history() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            env::temp_dir().join(format!("zipeek-logging-per-run-{}-{unique}", process::id()));
        let path = root.join("refinement.log");
        let mut writer = exclusive_file_writer(&path).unwrap();
        writer.write_all(b"original").unwrap();
        drop(writer);
        assert!(exclusive_file_writer(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"original");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn exact_file_is_utf8_and_append_only() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = env::temp_dir().join(format!("zipeek-logging-{}-{unique}", std::process::id()));
        let path = root.join("nested").join("refinement.log");
        for text in ["丏\n", "完成\n"] {
            let mut writer = file_writer(&path, FileRotation::Never).unwrap();
            writer.write_all(text.as_bytes()).unwrap();
            writer.flush().unwrap();
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), "丏\n完成\n");
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn json_events_flush_with_utf8_fields_and_without_ansi() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = env::temp_dir().join(format!(
            "zipeek-logging-json-{}-{unique}",
            std::process::id()
        ));
        let path = root.join("events.jsonl");
        let (writer, guard) = NonBlockingBuilder::default()
            .lossy(false)
            .finish(file_writer(&path, FileRotation::Never).unwrap());
        let subscriber = tracing_subscriber::registry().with(
            tracing_subscriber::fmt::layer()
                .json()
                .with_ansi(false)
                .with_writer(writer)
                .with_filter(EnvFilter::try_new("info").unwrap()),
        );
        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(record_id = 2976, headword = "丏", "Stage completed");
            tracing::debug!("filtered diagnostic");
        });
        drop(guard);
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("丏"));
        assert!(text.contains("2976"));
        assert!(text.contains("Stage completed"));
        assert!(!text.contains("filtered diagnostic"));
        assert!(!text.contains('\u{1b}'));
        assert_eq!(text.lines().count(), 1);
        fs::remove_dir_all(root).unwrap();
    }
}
