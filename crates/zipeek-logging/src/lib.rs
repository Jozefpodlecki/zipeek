use std::{
    env,
    error::Error,
    fs::{self, OpenOptions},
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
};

use tracing_appender::{
    non_blocking::{NonBlockingBuilder, WorkerGuard},
    rolling::{RollingFileAppender, Rotation},
};
use tracing_subscriber::{EnvFilter, Layer, layer::SubscriberExt, util::SubscriberInitExt};

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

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
        Ok(_) => Err(io::Error::new(io::ErrorKind::InvalidInput, format!("{name} is empty")).into()),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn file_writer(path: &Path, rotation: FileRotation) -> Result<Box<dyn Write + Send>> {
    let parent = path.parent().filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path.file_name().ok_or_else(|| invalid("ZIPEEK_LOG_FILE requires a filename"))?;
    fs::create_dir_all(parent)?;
    if rotation == FileRotation::Never {
        return Ok(Box::new(OpenOptions::new().create(true).append(true).open(path)?));
    }
    let prefix = name.to_str().ok_or_else(|| invalid("Rotating log filename must be UTF-8"))?;
    let rotation = match rotation {
        FileRotation::Hourly => Rotation::HOURLY,
        FileRotation::Daily => Rotation::DAILY,
        FileRotation::Never => Rotation::NEVER,
    };
    let writer = RollingFileAppender::builder()
        .rotation(rotation)
        .filename_prefix(prefix)
        .build(parent)?;
    Ok(Box::new(writer))
}

#[must_use = "keep the logging guard alive until shutdown to flush the file writer"]
pub fn init(default_filter: &str) -> Result<LoggingGuard> {
    let console_filter = optional_text("RUST_LOG")?.unwrap_or_else(|| default_filter.to_owned());
    let console = tracing_subscriber::fmt::layer()
        .with_writer(io::stderr)
        .with_ansi(io::stderr().is_terminal())
        .with_filter(EnvFilter::try_new(&console_filter)?);
    let registry = tracing_subscriber::registry().with(console);
    let Some(path) = env::var_os("ZIPEEK_LOG_FILE") else {
        registry.try_init()?;
        return Ok(LoggingGuard { _file_guard: None });
    };
    if path.is_empty() {
        return Err(invalid("ZIPEEK_LOG_FILE is empty").into());
    }
    let path = PathBuf::from(path);
    let format = FileFormat::parse(optional_text("ZIPEEK_LOG_FORMAT")?.as_deref())?;
    let rotation = FileRotation::parse(optional_text("ZIPEEK_LOG_ROTATION")?.as_deref())?;
    let file_filter = EnvFilter::try_new(optional_text("ZIPEEK_LOG_FILTER")?.unwrap_or(console_filter))?;
    let (writer, guard) = NonBlockingBuilder::default()
        .buffered_lines_limit(8192)
        .lossy(false)
        .finish(file_writer(&path, rotation)?);
    match format {
        FileFormat::Text => registry.with(tracing_subscriber::fmt::layer()
            .with_writer(writer)
            .with_ansi(false)
            .with_filter(file_filter)).try_init()?,
        FileFormat::Json => registry.with(tracing_subscriber::fmt::layer()
            .json()
            .with_writer(writer)
            .with_ansi(false)
            .with_filter(file_filter)).try_init()?,
    }
    Ok(LoggingGuard { _file_guard: Some(guard) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn invalid_formats_and_rotations_are_rejected() {
        assert_eq!(FileFormat::parse(None).unwrap(), FileFormat::Text);
        assert_eq!(FileFormat::parse(Some("json")).unwrap(), FileFormat::Json);
        assert!(FileFormat::parse(Some("xml")).is_err());
        assert_eq!(FileRotation::parse(None).unwrap(), FileRotation::Never);
        assert!(FileRotation::parse(Some("weekly")).is_err());
    }

    #[test]
    fn exact_file_is_utf8_and_append_only() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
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
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = env::temp_dir().join(format!("zipeek-logging-json-{}-{unique}", std::process::id()));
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
