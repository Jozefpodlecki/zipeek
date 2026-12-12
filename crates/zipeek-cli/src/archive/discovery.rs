use crate::error::CliError;
use crate::error::Result as ErrorResult;
use std::num::NonZeroU64;
use std::{
    env::var_os,
    fs::read_dir,
    io::{Error as IoError, ErrorKind},
    path::{Path, PathBuf},
};

pub fn latest_download_release() -> Result<PathBuf, CliError> {
    let home = var_os("USERPROFILE")
        .or_else(|| var_os("HOME"))
        .ok_or_else(|| {
            CliError::release_discovery(
                PathBuf::from("Downloads"),
                IoError::new(
                    ErrorKind::NotFound,
                    "USERPROFILE or HOME is not set; pass an explicit ZIP path",
                )
                .into(),
            )
        })?;
    let downloads = PathBuf::from(home).join("Downloads");
    latest_release_in(&downloads).map_err(|error| CliError::release_discovery(downloads, error))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct ReleaseNumber(NonZeroU64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ReleaseStage {
    Checkpoint,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct ReleaseKey {
    number: ReleaseNumber,
    stage: ReleaseStage,
    timestamp: chrono::NaiveDateTime,
}

fn release_key(name: &str) -> Option<ReleaseKey> {
    let rest = name.strip_prefix("zipeek-R")?.strip_suffix(".zip")?;
    let (number, remaining) = rest.split_once('-')?;
    if !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let number = ReleaseNumber(number.parse().ok()?);
    let (description_and_date, time) = remaining.rsplit_once('-')?;
    let (description, date) = description_and_date.rsplit_once('-')?;
    let (stage, description) = match description.strip_prefix("WIP-") {
        Some(description) => (ReleaseStage::Checkpoint, description),
        None => (ReleaseStage::Completed, description),
    };
    if description.split('-').any(|part| {
        part.is_empty()
            || !part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    }) || date.len() != 8
        || time.len() != 6
        || !date
            .bytes()
            .chain(time.bytes())
            .all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let timestamp =
        chrono::NaiveDateTime::parse_from_str(&format!("{date}-{time}"), "%Y%m%d-%H%M%S").ok()?;
    Some(ReleaseKey {
        number,
        stage,
        timestamp,
    })
}

fn latest_release_in(downloads: &Path) -> ErrorResult<PathBuf> {
    let mut matches = Vec::new();
    for entry in read_dir(downloads)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if let Some(key) = release_key(&name) {
            matches.push((
                key,
                entry.metadata()?.modified()?,
                name.into_owned(),
                entry.path(),
            ));
        }
    }
    matches.sort();
    matches
        .pop()
        .map(|(_, _, _, path)| path)
        .ok_or_else(|| {
            format!(
                "No numbered release (zipeek-R<number>-description-YYYYMMDD-HHMMSS.zip) or WIP checkpoint (zipeek-R<number>-WIP-description-YYYYMMDD-HHMMSS.zip) found in {}. Download a source release/checkpoint or pass an explicit ZIP path",
                downloads.display()
            )
            .into()
        })
}

#[cfg(test)]
mod tests {
    use std::error::Error as ErrorError;

    use super::{latest_release_in, release_key};
    use crate::{
        archive::{paths::SourceFiles, unpack},
        error::Result,
    };
    use std::{
        env, fs,
        path::Path,
        process,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[tokio::test]
    #[ignore = "Requires ZIPEEK_SOURCE_ARCHIVE pointing to the complete handoff ZIP"]
    async fn full_handoff_matches_source_after_native_unpack() -> Result<()> {
        let archive = env::var_os("ZIPEEK_SOURCE_ARCHIVE")
            .ok_or("Set ZIPEEK_SOURCE_ARCHIVE to the complete handoff ZIP")?;
        let archive = fs::canonicalize(archive)?;
        let name = archive
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("Archive filename must be UTF-8")?;
        assert!(
            release_key(name).is_some(),
            "Unrecognized handoff filename: {name}"
        );
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()?;
        let scratch = source.join("target").join(format!(
            "handoff-acceptance-{}-{}",
            process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        let restored = scratch.join("restored");
        fs::create_dir_all(&restored)?;
        let result = async {
            let candidate = scratch.join(name);
            fs::copy(&archive, &candidate)?;
            assert_eq!(latest_release_in(&scratch)?, candidate);
            unpack(&restored, &candidate).await?;
            let mut files = SourceFiles::new(&source);
            let mut count = 0;
            while let Some(file) = files.next_file().await? {
                let relative = file.strip_prefix(&source)?;
                assert_eq!(
                    fs::read(&file)?,
                    fs::read(restored.join(relative))?,
                    "Restored content differs: {}",
                    relative.display()
                );
                count += 1;
            }
            for required in ["Cargo.toml", "Cargo.lock", "AGENTS.md", "RELEASE_NOTES.md"] {
                assert!(restored.join(required).is_file());
            }
            println!("Verified native unpack and source equality for {count} files");
            Ok::<(), Box<dyn ErrorError + Send + Sync>>(())
        }
        .await;
        fs::remove_dir_all(&scratch)?;
        result
    }
}
