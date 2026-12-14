use std::env::VarError;
#[cfg(feature = "local-inference")]
use std::error::Error as StdError;
use std::io::Error as IoError;
use std::num::ParseIntError;
use std::path::PathBuf;
use thiserror::Error;
#[cfg(feature = "local-inference")]
use tokio::task::JoinError;

#[derive(Debug, Error)]
pub enum ModelResolutionError {
    #[error("Invalid GGUF model path: {0:?}")]
    InvalidPath(PathBuf),
    #[error("Invalid GGUF model header: {0:?}")]
    InvalidHeader(PathBuf),
    #[error("No GGUF model configured")]
    Missing,
    #[error("Multiple GGUF files in {0:?}; select a model explicitly")]
    Ambiguous(PathBuf),
    #[error("Cannot determine model working directory: {0}")]
    WorkingDirectory(#[source] IoError),
    #[error("Cannot locate the current executable: {0}")]
    Executable(#[source] IoError),
    #[error("Model search path is not a directory: {0:?}")]
    NotDirectory(PathBuf),
    #[error("Cannot inspect model directory {path:?}: {source}")]
    Directory {
        path: PathBuf,
        #[source]
        source: IoError,
    },
    #[error("Cannot access GGUF model {path:?}: {source}")]
    FileAccess {
        path: PathBuf,
        #[source]
        source: IoError,
    },
}

#[derive(Debug, Error)]
pub enum ModelConfigError {
    #[error(transparent)]
    Resolution(#[from] ModelResolutionError),
    #[error("Invalid ZIPEEK_AI_GPU_LAYERS value {value:?}: expected auto or a nonnegative integer")]
    InvalidGpuLayers {
        value: String,
        #[source]
        source: ParseIntError,
    },
    #[error("Invalid ZIPEEK_AI_CONTEXT value {value:?}: expected a nonnegative integer")]
    InvalidContext {
        value: String,
        #[source]
        source: ParseIntError,
    },
    #[error("ZIPEEK_AI_CONTEXT must be between 512 and 131072 (received {0})")]
    ContextOutOfRange(u32),
    #[error("Cannot read environment variable {name}: {source}")]
    Environment {
        name: &'static str,
        #[source]
        source: VarError,
    },
}

#[cfg(feature = "local-inference")]
#[derive(Debug, Error)]
pub enum ModelLoadError {
    #[error("Model directory must be valid UTF-8: {0:?}")]
    InvalidDirectory(PathBuf),
    #[error("Model filename must be valid UTF-8: {0:?}")]
    InvalidFilename(PathBuf),
    #[error("Model loading task failed: {0}")]
    Task(#[from] JoinError),
    #[error("Failed to initialize inference backend: {0}")]
    Backend(#[source] Box<dyn StdError + Send + Sync>),
}
