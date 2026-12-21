use std::{env, io, path::PathBuf};

use crate::{LoggingGuard, Result, init_with_default_file};

#[derive(Clone, Copy, Debug)]
pub enum AiService {
    Speech,
    Language,
    Image,
}

impl AiService {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Speech => "zipeek-tts-stt",
            Self::Language => "zipeek-ai-server",
            Self::Image => "zipeek-image-server",
        }
    }

    pub fn default_log_file(self) -> Result<PathBuf> {
        let root = if cfg!(windows) {
            env::var_os("LOCALAPPDATA").map(PathBuf::from)
        } else if cfg!(target_os = "macos") {
            env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Logs"))
        } else {
            env::var_os("XDG_STATE_HOME")
                .map(PathBuf::from)
                .or_else(|| {
                    env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state"))
                })
        }
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("Cannot resolve a user directory for AI service logs"))?;
        Ok(root
            .join("Zipeek/logs")
            .join(format!("{}.jsonl", self.name())))
    }
}

#[must_use = "retain the logging guard until service shutdown"]
pub fn init_service(service: AiService, default_filter: &str) -> Result<LoggingGuard> {
    let default_file = if env::var_os("ZIPEEK_LOG_FILE").is_some() {
        None
    } else {
        Some(service.default_log_file()?)
    };
    init_with_default_file(default_filter, default_file.as_deref())
}
