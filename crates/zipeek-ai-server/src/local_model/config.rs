use std::env::current_exe;
use std::env::var;
use std::env::{current_dir, var_os};
use std::error::Error as ErrorError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;
use std::fs;
use std::fs::File;
use std::fs::read_dir;
use std::io::Read;
use std::path::Path;

use std::path::PathBuf;

pub struct LocalModelConfig {
    pub path: PathBuf,
    pub gpu_layers: u32,
    pub context_tokens: u32,
}

impl LocalModelConfig {
    pub fn from_environment() -> Result<Self, String> {
        let path = ModelResolver::resolve(None)?.path.into_path();
        let gpu_layers = number_from_env("ZIPEEK_AI_GPU_LAYERS", 0)?;
        let context_tokens = number_from_env("ZIPEEK_AI_CONTEXT", 8192)?;
        if !(512..=131_072).contains(&context_tokens) {
            return Err("ZIPEEK_AI_CONTEXT must be between 512 and 131072".into());
        }
        Ok(Self {
            path,
            gpu_layers,
            context_tokens,
        })
    }
}

fn number_from_env(name: &str, default: u32) -> Result<u32, String> {
    var(name)
        .map(|text| text.parse::<u32>().map_err(|_| format!("Invalid {name}")))
        .unwrap_or(Ok(default))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelPath(PathBuf);

impl ModelPath {
    pub fn new(path: PathBuf) -> Result<Self, ModelResolutionError> {
        let path =
            fs::canonicalize(&path).map_err(|_| ModelResolutionError::InvalidPath(path.clone()))?;
        if !path.is_file()
            || !path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("gguf"))
        {
            return Err(ModelResolutionError::InvalidPath(path));
        }
        let mut magic = [0u8; 4];

        let mut file =
            File::open(&path).map_err(|_| ModelResolutionError::InvalidPath(path.clone()))?;
        file.read_exact(&mut magic)
            .map_err(|_| ModelResolutionError::InvalidPath(path.clone()))?;
        if &magic != b"GGUF" {
            return Err(ModelResolutionError::InvalidPath(path));
        }
        Ok(Self(path))
    }
    pub fn as_path(&self) -> &Path {
        &self.0
    }
    pub fn into_path(self) -> PathBuf {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelOrigin {
    Managed,
    External,
    EnvironmentVariable,
    DefaultDirectory,
}

impl ModelOrigin {
    pub fn label(self) -> &'static str {
        match self {
            Self::Managed => "Managed model",
            Self::External => "External model",
            Self::EnvironmentVariable => "ZIPEEK_AI_MODEL_PATH",
            Self::DefaultDirectory => "Default model directory",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedModel {
    pub path: ModelPath,
    pub origin: ModelOrigin,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelResolutionError {
    InvalidPath(PathBuf),
    Missing,
    Ambiguous(PathBuf),
    Directory(String),
}

impl Display for ModelResolutionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::InvalidPath(path) => {
                write!(f, "Invalid or missing GGUF model: {}", path.display())
            }
            Self::Missing => write!(f, "No GGUF model configured"),
            Self::Ambiguous(path) => write!(
                f,
                "Multiple GGUF files in {}; select a model explicitly",
                path.display()
            ),
            Self::Directory(error) => write!(f, "Cannot inspect model directory: {error}"),
        }
    }
}
impl ErrorError for ModelResolutionError {}
impl From<ModelResolutionError> for String {
    fn from(error: ModelResolutionError) -> Self {
        error.to_string()
    }
}

pub struct ModelResolver;
impl ModelResolver {
    pub fn resolve(
        selection: Option<(PathBuf, ModelOrigin)>,
    ) -> Result<ResolvedModel, ModelResolutionError> {
        if let Some((path, origin)) = selection.or_else(|| {
            var_os("ZIPEEK_AI_MODEL_PATH")
                .map(|path| (PathBuf::from(path), ModelOrigin::EnvironmentVariable))
        }) {
            return Ok(ResolvedModel {
                path: ModelPath::new(path)?,
                origin,
            });
        }
        let cwd =
            current_dir().map_err(|error| ModelResolutionError::Directory(error.to_string()))?;
        let executable_directory = current_exe()
            .ok()
            .and_then(|path| path.parent().map(PathBuf::from));
        let directories = [
            Some(cwd.join("models/ai")),
            executable_directory.map(|path| path.join("models/ai")),
        ];
        for directory in directories
            .into_iter()
            .flatten()
            .filter(|path| path.is_dir())
        {
            let mut candidates = read_dir(&directory)
                .map_err(|error| ModelResolutionError::Directory(error.to_string()))?
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| {
                    path.is_file()
                        && path
                            .extension()
                            .and_then(|ext| ext.to_str())
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("gguf"))
                });
            if let Some(path) = candidates.next() {
                if candidates.next().is_some() {
                    return Err(ModelResolutionError::Ambiguous(directory));
                }
                return Ok(ResolvedModel {
                    path: ModelPath::new(path)?,
                    origin: ModelOrigin::DefaultDirectory,
                });
            }
        }
        Err(ModelResolutionError::Missing)
    }
}

#[cfg(test)]
mod resolver_tests {
    use std::env;
    use std::fs;

    use super::*;

    #[test]
    fn explicit_selection_validates_the_file_header() {
        let directory = env::temp_dir().join(format!(
            "zipeek-gguf-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("fixture.gguf");
        fs::write(&path, b"GGUF").unwrap();
        let resolved = ModelResolver::resolve(Some((path.clone(), ModelOrigin::External))).unwrap();
        assert_eq!(resolved.origin, ModelOrigin::External);
        assert_eq!(
            resolved.path.as_path(),
            std::fs::canonicalize(&path).unwrap()
        );
        fs::write(&path, b"bad!").unwrap();
        assert!(matches!(
            ModelResolver::resolve(Some((path, ModelOrigin::External))),
            Err(ModelResolutionError::InvalidPath(_))
        ));
        fs::remove_dir_all(directory).unwrap();
    }
}
