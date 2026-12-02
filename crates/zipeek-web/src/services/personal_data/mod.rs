use super::database::backend::DatabaseBackend;

use std::error::Error as StdError;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;
use super::database::backend::selected;

use std::fmt::Display;
use chrono::{SecondsFormat, Utc};
use zipeek_db::wasm::PersonalDbProbe;
use zipeek_services::database::DatabaseService;

mod backup;
mod error;
mod files;
mod opfs;
mod storage;

use web_sys::{Document, Navigator, Storage};

pub use backup::Category as PersonalCategory;
pub use error::PersonalDataError;
pub(crate) use files::download_learning_database;
use storage::PersonalStorage;
use crate::services::word_sets_repository::WordSetRepository;
use crate::services::word_sets::UserWordSet;
pub(crate) use opfs::{OpfsEntry, OpfsStore};

#[derive(Clone)]
pub struct PersonalDataService {
    storage: PersonalStorage,
    word_sets: WordSetRepository,
    document: Document,
    opfs: OpfsStore,
}

impl PersonalDataService {
    pub(crate) fn new(storage: Storage, document: Document, navigator: Navigator, word_sets: WordSetRepository) -> Self {
        Self {
            storage: PersonalStorage::new(storage),
            word_sets,
            document,
            opfs: OpfsStore::new(navigator),
        }
    }

    pub async fn export_backup(&self) -> Result<String, PersonalDataError> {
        let timestamp = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
        let sets = self.word_sets.read().await.map_err(PersonalDataError::Storage)?;
        self.storage.export(timestamp, &sets)
    }

    pub fn preview_backup(&self, raw: &str) -> Result<String, PersonalDataError> {
        backup::preview(raw)
    }

    pub async fn import_backup(&self, raw: &str) -> Result<String, PersonalDataError> {
        let backup = backup::parse(raw)?;
        let count = backup.data.len();
        let replacement = backup.data.get(PersonalCategory::WordSets.name()).map(|value| {
            serde_json::from_value::<Vec<UserWordSet>>(value.clone()).map_err(|error| PersonalDataError::InvalidBackup(error.to_string()))
        }).transpose()?;
        self.replace_collections(replacement, || self.storage.import(backup)).await?;
        Ok(format!("Restored {count} personal-data categories."))
    }

    async fn replace_collections(&self, replacement: Option<Vec<UserWordSet>>, change_local: impl FnOnce() -> Result<(), PersonalDataError>) -> Result<(), PersonalDataError> {
        let committed = if let Some(next) = replacement {
            let previous = self.word_sets.read().await.map_err(PersonalDataError::Storage)?;
            self.word_sets.write(previous.clone(), next.clone()).await.map_err(PersonalDataError::Storage)?;
            Some((previous, next))
        } else { None };
        let result = change_local();
        if let Err(error) = result {
            if let Some((previous, next)) = committed {
                let rollback = self.word_sets.write(next, previous).await;
                self.word_sets.notify_consumers();
                return Err(PersonalDataError::PartialRollback {
                    operation: error.to_string(),
                    rollback: match rollback { Ok(()) => "succeeded".into(), Err(error) => format!("failed: {error}") },
                });
            }
            return Err(error);
        }
        if committed.is_some() { self.word_sets.notify_consumers(); }
        Ok(())
    }

    pub fn download_backup(&self, raw: &str) -> Result<(), PersonalDataError> {
        files::download(&self.document, raw)
    }

    pub async fn pick_backup_file(&self) -> Result<String, PersonalDataError> {
        files::pick(&self.document).await
    }

    pub async fn storage_status(&self) -> Result<String, PersonalDataError> {
        self.opfs.status().await
    }

    pub async fn save_snapshot(&self) -> Result<String, PersonalDataError> {
        let raw = self.export_backup().await?;
        self.opfs.save(&raw).await
    }

    pub async fn read_snapshot(&self) -> Result<String, PersonalDataError> {
        self.opfs.read().await
    }

    pub async fn delete_snapshot(&self) -> Result<String, PersonalDataError> {
        self.opfs.delete().await
    }

    pub async fn probe_opfs(&self) -> Result<String, PersonalDataError> {
        self.opfs.probe().await
    }

    pub async fn delete_selected(&self, names: &[String]) -> Result<String, PersonalDeletionError> {
        let categories = validate_deletion(names)?;
        let replacement = categories.contains(&PersonalCategory::WordSets).then(Vec::new);
        self.replace_collections(replacement, || self.storage.delete(&categories)).await
            .map_err(|error| PersonalDeletionError::Categories(error.to_string()))?;
        let description = format!("Deleted {} personal-data categories.", categories.len());
        self.delete_snapshot()
            .await
            .map_err(|error| PersonalDeletionError::SnapshotAfterCategories(error.to_string()))?;
        Ok(format!("{description} Private snapshot removed."))
    }
}

pub fn error_message(error: impl Display) -> String {
    error.to_string()
}

pub async fn probe_personal_duckdb(
    database: &DatabaseService,
    document: &Document,
) -> Result<String, String> {
    if selected()? == DatabaseBackend::Native {
        let rows = database
            .history_rows()
            .await
            .map_err(|error| error.to_string())?;
        return Ok(format!(
            "Native DuckDB learning-history access succeeded ({} sessions)",
            rows.len()
        ));
    }
    PersonalDbProbe::run(document)
        .await
        .map(|report| report.message())
        .map_err(|error| error.to_string())
}

#[derive(Debug, PartialEq, Eq)]
pub enum PersonalDeletionError {
    InvalidSelection(String),
    Categories(String),
    SnapshotAfterCategories(String),
}

impl Display for PersonalDeletionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::InvalidSelection(message) => {
                write!(formatter, "Deletion selection is invalid: {message}")
            }
            Self::Categories(message) => {
                write!(formatter, "No categories confirmed deleted: {message}")
            }
            Self::SnapshotAfterCategories(message) => write!(
                formatter,
                "Categories deleted, but private snapshot deletion failed: {message}. Retry snapshot deletion."
            ),
        }
    }
}

impl StdError for PersonalDeletionError {}

pub fn validate_deletion(names: &[String]) -> Result<Vec<PersonalCategory>, PersonalDeletionError> {
    if names.is_empty() {
        return Err(PersonalDeletionError::InvalidSelection(
            "Choose at least one category".into(),
        ));
    }
    let mut categories = Vec::with_capacity(names.len());
    for name in names {
        let category = PersonalCategory::try_from(name.as_str())
            .map_err(|error| PersonalDeletionError::InvalidSelection(error.to_string()))?;
        if categories.contains(&category) {
            return Err(PersonalDeletionError::InvalidSelection(
                "Duplicate category".into(),
            ));
        }
        categories.push(category);
    }
    Ok(categories)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deletion_rejects_duplicate_and_invalid_categories() {
        assert!(validate_deletion(&[]).is_err());
        assert!(validate_deletion(&["word_sets".into(), "word_sets".into()]).is_err());
        assert!(validate_deletion(&["unexpected".into()]).is_err());
        assert_eq!(
            validate_deletion(&["word_sets".into(), "exclusions".into()])
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn snapshot_failure_does_not_claim_total_failure() {
        let error = PersonalDeletionError::SnapshotAfterCategories("offline".into());
        assert!(error.to_string().contains("Categories deleted"));
    }
}
