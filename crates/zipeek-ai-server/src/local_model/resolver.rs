use std::env::{current_dir, current_exe, var_os};
use std::fs::{self, File, read_dir};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use super::ModelResolutionError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelPath(PathBuf);

impl ModelPath {
    pub fn new(path: PathBuf) -> Result<Self, ModelResolutionError> {
        let path = fs::canonicalize(&path).map_err(|source| ModelResolutionError::FileAccess {
            path,
            source,
        })?;
        let metadata = fs::metadata(&path).map_err(|source| ModelResolutionError::FileAccess {
            path: path.clone(),
            source,
        })?;
        if !metadata.is_file() || !has_gguf_extension(&path) {
            return Err(ModelResolutionError::InvalidPath(path));
        }
        let mut magic = [0u8; 4];
        let mut file = File::open(&path).map_err(|source| ModelResolutionError::FileAccess {
            path: path.clone(),
            source,
        })?;
        file.read_exact(&mut magic)
            .map_err(|source| ModelResolutionError::FileAccess {
                path: path.clone(),
                source,
            })?;
        if &magic != b"GGUF" {
            return Err(ModelResolutionError::InvalidHeader(path));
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
    pub const fn label(self) -> &'static str {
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

        let cwd = current_dir().map_err(ModelResolutionError::WorkingDirectory)?;
        if let Some(model) = Self::resolve_directory(&cwd.join("models/ai"))? {
            return Ok(model);
        }
        let executable = current_exe().map_err(ModelResolutionError::Executable)?;
        if let Some(directory) = executable.parent()
            && let Some(model) = Self::resolve_directory(&directory.join("models/ai"))?
        {
            return Ok(model);
        }
        Err(ModelResolutionError::Missing)
    }

    fn resolve_directory(directory: &Path) -> Result<Option<ResolvedModel>, ModelResolutionError> {
        let metadata = match fs::metadata(directory) {
            Ok(metadata) => metadata,
            Err(source) if source.kind() == ErrorKind::NotFound => return Ok(None),
            Err(source) => {
                return Err(ModelResolutionError::Directory {
                    path: directory.to_owned(),
                    source,
                });
            }
        };
        if !metadata.is_dir() {
            return Err(ModelResolutionError::NotDirectory(directory.to_owned()));
        }
        let entries = read_dir(directory).map_err(|source| ModelResolutionError::Directory {
            path: directory.to_owned(),
            source,
        })?;
        let mut candidate = None;
        for entry in entries {
            let entry = entry.map_err(|source| ModelResolutionError::Directory {
                path: directory.to_owned(),
                source,
            })?;
            let path = entry.path();
            if !has_gguf_extension(&path) {
                continue;
            }
            let metadata =
                fs::metadata(&path).map_err(|source| ModelResolutionError::FileAccess {
                    path: path.clone(),
                    source,
                })?;
            if !metadata.is_file() {
                continue;
            }
            if candidate.replace(path).is_some() {
                return Err(ModelResolutionError::Ambiguous(directory.to_owned()));
            }
        }
        candidate
            .map(|path| {
                Ok(ResolvedModel {
                    path: ModelPath::new(path)?,
                    origin: ModelOrigin::DefaultDirectory,
                })
            })
            .transpose()
    }
}

fn has_gguf_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("gguf"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::error::Error as StdError;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn fixture_directory() -> PathBuf {
        let directory = env::temp_dir().join(format!(
            "zipeek-gguf-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        directory
    }

    #[test]
    fn explicit_selection_validates_the_file_header() {
        let directory = fixture_directory();
        let path = directory.join("fixture.gguf");
        fs::write(&path, b"GGUF").unwrap();
        let resolved = ModelResolver::resolve(Some((path.clone(), ModelOrigin::External))).unwrap();
        assert_eq!(resolved.origin, ModelOrigin::External);
        assert_eq!(resolved.path.as_path(), fs::canonicalize(&path).unwrap());
        fs::write(&path, b"bad!").unwrap();
        assert!(matches!(
            ModelResolver::resolve(Some((path, ModelOrigin::External))),
            Err(ModelResolutionError::InvalidHeader(_))
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn missing_model_file_retains_io_source() {
        let directory = fixture_directory();
        let error = ModelPath::new(directory.join("missing.gguf")).unwrap_err();
        assert!(matches!(
            &error,
            ModelResolutionError::FileAccess { source, .. }
                if source.kind() == ErrorKind::NotFound
        ));
        assert!(error.source().is_some());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn truncated_model_header_retains_io_source() {
        let directory = fixture_directory();
        let path = directory.join("truncated.gguf");
        fs::write(&path, b"GG").unwrap();
        let error = ModelPath::new(path).unwrap_err();
        assert!(matches!(
            &error,
            ModelResolutionError::FileAccess { source, .. }
                if source.kind() == ErrorKind::UnexpectedEof
        ));
        assert!(error.source().is_some());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn directory_discovery_distinguishes_missing_unique_and_ambiguous_models() {
        let directory = fixture_directory();
        assert!(
            ModelResolver::resolve_directory(&directory.join("absent"))
                .unwrap()
                .is_none()
        );
        assert!(ModelResolver::resolve_directory(&directory).unwrap().is_none());
        fs::write(directory.join("readme.txt"), b"not a model").unwrap();
        fs::write(directory.join("one.GGUF"), b"GGUF").unwrap();
        let model = ModelResolver::resolve_directory(&directory).unwrap().unwrap();
        assert_eq!(model.origin, ModelOrigin::DefaultDirectory);
        assert_eq!(
            model.path.as_path(),
            fs::canonicalize(directory.join("one.GGUF")).unwrap()
        );
        fs::write(directory.join("two.gguf"), b"GGUF").unwrap();
        assert!(matches!(
            ModelResolver::resolve_directory(&directory),
            Err(ModelResolutionError::Ambiguous(path)) if path == directory
        ));
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn invalid_search_directory_is_not_reported_as_missing() {
        let directory = fixture_directory();
        let file = directory.join("not-a-directory");
        fs::write(&file, b"file").unwrap();
        assert!(matches!(
            ModelResolver::resolve_directory(&file),
            Err(ModelResolutionError::NotDirectory(path)) if path == file
        ));
        fs::remove_dir_all(directory).unwrap();
    }
}
