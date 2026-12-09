use std::{
    collections::HashSet,
    ops::{Deref, DerefMut},
    path::{Path, PathBuf},
};

use async_zip::tokio::read::seek::ZipFileReader;
use tokio::{
    fs::{self, File},
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader, copy},
};
use tokio_util::compat::FuturesAsyncReadCompatExt;

use super::super::{
    error::{ArchiveError, ArchiveResult},
    paths::{ignored, protected_generated_asset, safe_relative},
};

struct SourceArchive(ZipFileReader<BufReader<File>>);

impl SourceArchive {
    async fn new(path: &Path) -> ArchiveResult<Self> {
        let input = BufReader::new(File::open(path).await?);
        Ok(Self(ZipFileReader::with_tokio(input).await?))
    }
}

impl Deref for SourceArchive {
    type Target = ZipFileReader<BufReader<File>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for SourceArchive {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

const MAX_ARCHIVE_ENTRIES: usize = 40_000;
const MAX_ENTRY_BYTES: u64 = 256 * 1024 * 1024;
const MAX_ARCHIVE_BYTES: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Clone, Copy)]
pub(super) struct ArchiveLimits {
    pub(super) entries: usize,
    pub(super) entry_bytes: u64,
    pub(super) total_bytes: u64,
}

const SOURCE_LIMITS: ArchiveLimits = ArchiveLimits {
    entries: MAX_ARCHIVE_ENTRIES,
    entry_bytes: MAX_ENTRY_BYTES,
    total_bytes: MAX_ARCHIVE_BYTES,
};

#[derive(Default)]
struct ExtractionState {
    declared_bytes: u64,
    seen_paths: HashSet<PathBuf>,
    case_folded_paths: HashSet<String>,
    created_directories: HashSet<PathBuf>,
}

impl ExtractionState {
    fn validate_file(
        &mut self,
        name: &str,
        declared_size: u64,
        is_symlink: bool,
        limits: ArchiveLimits,
    ) -> ArchiveResult<Option<PathBuf>> {
        if declared_size > limits.entry_bytes {
            return Err(ArchiveError::EntryTooLarge {
                path: name.to_owned(),
                size: declared_size,
                limit: limits.entry_bytes,
            });
        }

        let total = self
            .declared_bytes
            .checked_add(declared_size)
            .ok_or(ArchiveError::ExtractionSizeOverflow)?;

        if total > limits.total_bytes {
            return Err(ArchiveError::ArchiveTooLarge {
                size: total,
                limit: limits.total_bytes,
            });
        }

        let relative = safe_relative(name).map_err(|_| ArchiveError::InvalidEntryPath {
            path: name.to_owned(),
        })?;

        if self.seen_paths.contains(&relative) {
            return Err(ArchiveError::DuplicateEntry { path: relative });
        }

        let case_folded = relative.to_string_lossy().to_lowercase();
        if self.case_folded_paths.contains(&case_folded) {
            return Err(ArchiveError::CaseCollision { path: relative });
        }

        if is_symlink {
            return Err(ArchiveError::SymlinkEntry { path: relative });
        }

        if relative
            .components()
            .any(|part| ignored(&part.as_os_str().to_string_lossy()))
        {
            return Err(ArchiveError::ExcludedEntry { path: relative });
        }

        self.declared_bytes = total;
        self.seen_paths.insert(relative.clone());
        self.case_folded_paths.insert(case_folded);

        if protected_generated_asset(&relative) {
            return Ok(None);
        }

        Ok(Some(relative))
    }

    async fn create_parent(&mut self, destination: &Path) -> ArchiveResult<()> {
        let parent = destination
            .parent()
            .ok_or_else(|| ArchiveError::InvalidDestination {
                path: destination.to_owned(),
            })?;

        if !self.created_directories.contains(parent) {
            fs::create_dir_all(parent).await?;
            self.created_directories.insert(parent.to_owned());
        }

        Ok(())
    }
}

pub(super) async fn extract(archive: &Path, stage: &Path) -> ArchiveResult<()> {
    extract_with_limits(archive, stage, SOURCE_LIMITS).await
}

pub(super) async fn extract_with_limits(
    archive: &Path,
    stage: &Path,
    limits: ArchiveLimits,
) -> ArchiveResult<()> {
    let mut zip = SourceArchive::new(archive).await?;
    let entry_count = zip.file().entries().len();

    if entry_count > limits.entries {
        return Err(ArchiveError::TooManyEntries {
            count: entry_count,
            limit: limits.entries,
        });
    }

    let mut state = ExtractionState::default();

    for index in 0..entry_count {
        let entry = &zip.file().entries()[index];
        if entry.dir()? {
            continue;
        }

        let declared_size = entry.uncompressed_size();
        let name = entry
            .filename()
            .as_str()
            .map_err(|error| ArchiveError::InvalidEntryName {
                details: error.to_string(),
            })?;
        let is_symlink = entry
            .unix_permissions()
            .is_some_and(|mode| mode & 0o170000 == 0o120000);

        let Some(relative) = state.validate_file(name, declared_size, is_symlink, limits)? else {
            continue;
        };

        let destination = stage.join(&relative);
        state.create_parent(&destination).await?;

        let mut source = zip.reader_with_entry(index).await?;
        let copied = {
            let mut reader = (&mut source).compat();
            copy_entry(&mut reader, &destination, limits.entry_bytes, &relative).await?
        };

        if copied != declared_size {
            return Err(ArchiveError::EntrySizeMismatch {
                path: relative,
                declared: declared_size,
                actual: copied,
            });
        }

        let actual_crc = source.compute_hash();
        let expected_crc = source.entry().crc32();
        if actual_crc != expected_crc {
            return Err(ArchiveError::ChecksumMismatch {
                path: relative,
                expected: expected_crc,
                actual: actual_crc,
            });
        }
    }

    Ok(())
}

async fn copy_entry<R>(
    reader: &mut R,
    destination: &Path,
    max_bytes: u64,
    relative: &Path,
) -> ArchiveResult<u64>
where
    R: AsyncRead + Unpin,
{
    let mut output = File::create(destination).await?;
    let mut bounded = reader.take(max_bytes.saturating_add(1));
    let copied = copy(&mut bounded, &mut output).await?;
    output.flush().await?;

    if copied > max_bytes {
        return Err(ArchiveError::EntryTooLarge {
            path: relative.to_string_lossy().into_owned(),
            size: copied,
            limit: max_bytes,
        });
    }

    Ok(copied)
}

#[cfg(test)]
mod tests {
    use super::{ArchiveLimits, ExtractionState};
    use crate::archive::error::ArchiveError;

    const LIMITS: ArchiveLimits = ArchiveLimits {
        entries: 4,
        entry_bytes: 16,
        total_bytes: 32,
    };

    #[test]
    fn rejects_duplicate_and_case_colliding_paths() {
        let mut state = ExtractionState::default();
        assert!(state.validate_file("src/main.rs", 4, false, LIMITS).is_ok());
        assert!(matches!(
            state.validate_file("src/main.rs", 4, false, LIMITS),
            Err(ArchiveError::DuplicateEntry { .. })
        ));
        assert!(matches!(
            state.validate_file("SRC/MAIN.rs", 4, false, LIMITS),
            Err(ArchiveError::CaseCollision { .. })
        ));
    }

    #[test]
    fn rejects_unsafe_and_excluded_paths() {
        let cases = [
            ("../outside", false),
            ("target/output.rs", false),
            ("crates/zipeek-app/.tmp/duckdb_temp_44296_0_owner", false),
            (
                "crates/zipeek-app/duckdb_temp_44296_0_storage_DEFAULT-0.tmp",
                false,
            ),
            ("src/link.rs", true),
        ];
        for (name, is_symlink) in cases {
            let mut state = ExtractionState::default();
            assert!(state.validate_file(name, 1, is_symlink, LIMITS).is_err());
        }
    }

    #[test]
    fn applies_entry_and_cumulative_size_limits() {
        let mut state = ExtractionState::default();
        assert!(state.validate_file("a.rs", 16, false, LIMITS).is_ok());
        assert!(state.validate_file("b.rs", 16, false, LIMITS).is_ok());
        assert!(matches!(
            state.validate_file("c.rs", 1, false, LIMITS),
            Err(ArchiveError::ArchiveTooLarge { .. })
        ));

        let mut state = ExtractionState::default();
        assert!(matches!(
            state.validate_file("large.rs", 17, false, LIMITS),
            Err(ArchiveError::EntryTooLarge { .. })
        ));
    }

    #[test]
    fn skips_stroke_assets_without_skipping_other_files() {
        let mut state = ExtractionState::default();
        assert!(
            state
                .validate_file(
                    "crates/zipeek-web/static/hanzi-strokes/data.json",
                    4,
                    false,
                    LIMITS,
                )
                .unwrap()
                .is_none()
        );
        assert!(
            state
                .validate_file("crates/zipeek-web/static/keep.txt", 4, false, LIMITS)
                .unwrap()
                .is_some()
        );
    }
}
