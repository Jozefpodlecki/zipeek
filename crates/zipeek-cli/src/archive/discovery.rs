use crate::error::CliError;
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
struct ReleaseNumber(std::num::NonZeroU64);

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

fn latest_release_in(downloads: &Path) -> crate::error::Result<PathBuf> {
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
