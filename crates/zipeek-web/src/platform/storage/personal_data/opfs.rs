use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::rc::Rc;

use zipeek_browser::storage::{PrivateStorage, PrivateStorageError};

use super::error::PersonalDataError;
use zipeek_services::word_sets::WordSetRepository;
use zipeek_application::personal_data::backup::{MAX_IMPORT_BYTES, parse};

pub use zipeek_browser::storage::{PrivateEntry as OpfsEntry, PrivateEntryKind as OpfsEntryKind};

const SNAPSHOT_FILE: &str = "zipeek-learning-snapshot-v1.json";
const MAX_DIRECTORY_ENTRIES: usize = 500;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpfsDirectoryListing {
    pub entries: Vec<OpfsEntry>,
    pub truncated: bool,
}

#[derive(Clone)]
pub struct OpfsStore(Rc<Result<PrivateStorage, Rc<PrivateStorageError>>>);

impl Debug for OpfsStore {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.debug_struct("OpfsStore").finish_non_exhaustive()
    }
}

impl PartialEq for OpfsStore {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl OpfsStore {
    pub fn new(storage: Result<PrivateStorage, PrivateStorageError>) -> Self {
        Self(Rc::new(storage.map_err(Rc::new)))
    }

    fn storage(&self) -> Result<&PrivateStorage, PersonalDataError> {
        self.0
            .as_ref()
            .as_ref()
            .map_err(|error| PersonalDataError::PrivateStorage(error.clone()))
    }

    pub async fn list_root(&self) -> Result<OpfsDirectoryListing, PersonalDataError> {
        let listing = self
            .storage()?
            .root()
            .await?
            .list(MAX_DIRECTORY_ENTRIES)
            .await?;
        Ok(OpfsDirectoryListing {
            entries: listing.entries,
            truncated: listing.truncated,
        })
    }

    pub async fn status(&self) -> Result<String, PersonalDataError> {
        let estimate = self.storage()?.estimate().await?;
        let size = |value: Option<f64>| {
            value
                .filter(|value| value.is_finite() && *value >= 0.0)
                .map(|value| format!("{:.0} MiB", value / 1_048_576.0))
                .unwrap_or_else(|| "unknown".to_owned())
        };
        Ok(format!(
            "Private storage: available ? Estimated origin usage: {} ? Estimated quota: {}",
            size(estimate.get_usage()),
            size(estimate.get_quota())
        ))
    }

    pub async fn save(&self, contents: &str) -> Result<String, PersonalDataError> {
        parse(contents)?;
        self.storage()?
            .root()
            .await?
            .write_text(SNAPSHOT_FILE, contents)
            .await?;
        Ok("Private browser snapshot saved. Keep a downloaded backup for device loss.".to_owned())
    }

    pub async fn read(&self) -> Result<String, PersonalDataError> {
        let file = self.storage()?.open_file(SNAPSHOT_FILE).await?;
        let contents = file.read_text(MAX_IMPORT_BYTES as u64).await?;
        parse(&contents)?;
        Ok(contents)
    }

    pub async fn delete(&self) -> Result<String, PersonalDataError> {
        self.storage()?
            .root()
            .await?
            .remove(SNAPSHOT_FILE, false)
            .await?;
        Ok("Private browser snapshot deleted".to_owned())
    }

    pub async fn probe(&self) -> Result<String, PersonalDataError> {
        let root = self.storage()?.root().await?;
        let token = WordSetRepository::generate_id().map_err(PersonalDataError::Opfs)?.to_string();
        let filename = format!("zipeek-opfs-probe-{token}.tmp");
        let contents = format!("zipeek-opfs-roundtrip:{token}");
        let result = async {
            root.write_text(&filename, &contents).await?;
            let found = root
                .open_file(&filename)
                .await?
                .read_text(MAX_IMPORT_BYTES as u64)
                .await?;
            if found != contents {
                return Err(PersonalDataError::Opfs(
                    "Private storage readback mismatch".into(),
                ));
            }
            Ok(
                "Private storage write, close, reopen, and read verified for this session"
                    .to_owned(),
            )
        }
        .await;
        let cleanup = root
            .remove(&filename, false)
            .await
            .map_err(PersonalDataError::from);
        match (result, cleanup) {
            (Ok(message), Ok(())) => Ok(message),
            (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
            (Err(operation), Err(cleanup)) => Err(PersonalDataError::Cleanup {
                operation: Box::new(operation),
                cleanup: Box::new(cleanup),
            }),
        }
    }
}
