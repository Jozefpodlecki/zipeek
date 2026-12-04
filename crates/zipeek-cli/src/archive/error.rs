use std::{
    error::Error,
    fmt, io,
    path::{PathBuf, StripPrefixError},
    time::SystemTimeError,
};

#[derive(Debug)]
pub enum ArchiveError {
    Io(io::Error),
    Zip(async_zip::error::ZipError),
    Path(StripPrefixError),
    Clock(SystemTimeError),
    Invalid(String),
    TooManyEntries {
        count: usize,
        limit: usize,
    },
    EntryTooLarge {
        path: String,
        size: u64,
        limit: u64,
    },
    ArchiveTooLarge {
        size: u64,
        limit: u64,
    },
    ExtractionSizeOverflow,
    InvalidEntryName {
        details: String,
    },
    InvalidEntryPath {
        path: String,
    },
    DuplicateEntry {
        path: PathBuf,
    },
    CaseCollision {
        path: PathBuf,
    },
    SymlinkEntry {
        path: PathBuf,
    },
    ExcludedEntry {
        path: PathBuf,
    },
    InvalidDestination {
        path: PathBuf,
    },
    EntrySizeMismatch {
        path: PathBuf,
        declared: u64,
        actual: u64,
    },
    ChecksumMismatch {
        path: PathBuf,
        expected: u32,
        actual: u32,
    },
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "archive I/O: {error}"),
            Self::Zip(error) => write!(f, "ZIP operation: {error}"),
            Self::Path(error) => write!(f, "archive path: {error}"),
            Self::Clock(error) => write!(f, "archive timestamp: {error}"),
            Self::Invalid(message) => f.write_str(message),
            Self::TooManyEntries { count, limit } => {
                write!(f, "archive has {count} entries (limit: {limit})")
            }
            Self::EntryTooLarge { path, size, limit } => {
                write!(f, "archive entry {path} has {size} bytes (limit: {limit})")
            }
            Self::ArchiveTooLarge { size, limit } => {
                write!(
                    f,
                    "archive declares {size} extracted bytes (limit: {limit})"
                )
            }
            Self::ExtractionSizeOverflow => f.write_str("archive extraction size overflow"),
            Self::InvalidEntryName { details } => {
                write!(f, "invalid archive entry filename: {details}")
            }
            Self::InvalidEntryPath { path } => write!(f, "invalid archive entry path: {path}"),
            Self::DuplicateEntry { path } => {
                write!(f, "duplicate archive entry: {}", path.display())
            }
            Self::CaseCollision { path } => {
                write!(
                    f,
                    "case-insensitive archive path collision: {}",
                    path.display()
                )
            }
            Self::SymlinkEntry { path } => write!(f, "archive symlink refused: {}", path.display()),
            Self::ExcludedEntry { path } => {
                write!(
                    f,
                    "archive contains excluded build path: {}",
                    path.display()
                )
            }
            Self::InvalidDestination { path } => {
                write!(f, "invalid extraction destination: {}", path.display())
            }
            Self::EntrySizeMismatch {
                path,
                declared,
                actual,
            } => write!(
                f,
                "archive entry {} declares {declared} bytes but extracted {actual}",
                path.display()
            ),
            Self::ChecksumMismatch {
                path,
                expected,
                actual,
            } => write!(
                f,
                "archive entry {} CRC32 mismatch: expected {expected:08x}, got {actual:08x}",
                path.display()
            ),
        }
    }
}

impl Error for ArchiveError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Zip(error) => Some(error),
            Self::Path(error) => Some(error),
            Self::Clock(error) => Some(error),
            Self::Invalid(_)
            | Self::TooManyEntries { .. }
            | Self::EntryTooLarge { .. }
            | Self::ArchiveTooLarge { .. }
            | Self::ExtractionSizeOverflow
            | Self::InvalidEntryName { .. }
            | Self::InvalidEntryPath { .. }
            | Self::DuplicateEntry { .. }
            | Self::CaseCollision { .. }
            | Self::SymlinkEntry { .. }
            | Self::ExcludedEntry { .. }
            | Self::InvalidDestination { .. }
            | Self::EntrySizeMismatch { .. }
            | Self::ChecksumMismatch { .. } => None,
        }
    }
}

impl From<io::Error> for ArchiveError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
impl From<async_zip::error::ZipError> for ArchiveError {
    fn from(error: async_zip::error::ZipError) -> Self {
        Self::Zip(error)
    }
}
impl From<StripPrefixError> for ArchiveError {
    fn from(error: StripPrefixError) -> Self {
        Self::Path(error)
    }
}
impl From<SystemTimeError> for ArchiveError {
    fn from(error: SystemTimeError) -> Self {
        Self::Clock(error)
    }
}

pub type ArchiveResult<T> = std::result::Result<T, ArchiveError>;
