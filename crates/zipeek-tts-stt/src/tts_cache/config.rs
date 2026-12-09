use std::{env, io, path::PathBuf};

const DEFAULT_MAX_MIB: u64 = 512;
const MAX_MIB: u64 = 16 * 1024;

pub struct DiskConfig {
    pub directory: PathBuf,
    pub max_bytes: u64,
}

impl DiskConfig {
    pub fn from_env() -> io::Result<Option<Self>> {
        let max_mib = match env::var("ZIPEEK_TTS_CACHE_MAX_MIB") {
            Ok(value) => value.parse::<u64>().map_err(|_| invalid_limit())?,
            Err(env::VarError::NotPresent) => DEFAULT_MAX_MIB,
            Err(_) => return Err(invalid_limit()),
        };
        if max_mib > MAX_MIB {
            return Err(invalid_limit());
        }
        if max_mib == 0 {
            return Ok(None);
        }
        let directory = match env::var_os("ZIPEEK_TTS_CACHE_DIR") {
            Some(path) if path.is_empty() => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "ZIPEEK_TTS_CACHE_DIR must not be empty",
                ));
            }
            Some(path) => PathBuf::from(path),
            None => default_directory(),
        };
        Ok(Some(Self {
            directory,
            max_bytes: max_mib * 1024 * 1024,
        }))
    }
}

fn invalid_limit() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "ZIPEEK_TTS_CACHE_MAX_MIB must be an integer between 0 and 16384",
    )
}

fn default_directory() -> PathBuf {
    let root = env::var_os("LOCALAPPDATA")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("XDG_CACHE_HOME")
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        })
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")));
    root.map(|root| root.join("Zipeek").join("speech").join("tts-cache"))
        .unwrap_or_else(|| PathBuf::from("target/zipeek-tts-cache"))
}
