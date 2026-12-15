use std::{fmt, future::Future};

use thiserror::Error;
use web_sys::Storage;
use zipeek_application::notifications::AppNotifications;
use zipeek_application::personal_data::word_sets::WordSetSnapshots;
use zipeek_browser::storage::{BrowserLockError, BrowserLockService};
use zipeek_db::word_sets::{ReplaceWordSets, UserWordSet, WordSetId, decode, validate};

use crate::database::DatabaseService;
use crate::dictionary::{Database, Dictionary};
use crate::message as service_message;
use crate::preferences::PreferencesStore;

pub const KEY: &str = "zipeek.user_word_sets.v1";
pub const ACTIVE_SET_KEY: &str = "zipeek.active_dictionary_word_set.v1";
const TRANSFER_KEY: &str = "zipeek.word_sets_transfer_pending.v1";
pub const REVISION_KEY: &str = "zipeek.word_sets_revision.v1";
const LOCK_NAME: &str = "zipeek-word-sets-repository";

#[derive(Debug, Error)]
pub enum WordSetError {
    #[error("Saved Word Set no longer exists")]
    NotFound,
    #[error("Word Set storage failed: {0}")]
    Storage(String),
    #[error(transparent)]
    Lock(#[from] BrowserLockError),
}

impl WordSetError {
    fn display_message(self) -> String {
        match self {
            Self::Storage(message) => message,
            other => other.to_string(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct WordSetRepository {
    storage: Storage,
    locks: Result<BrowserLockService, BrowserLockError>,
    database: DatabaseService,
    dictionary: Dictionary,
    preferences: PreferencesStore,
    notifications: AppNotifications,
}

impl fmt::Debug for WordSetRepository {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WordSetRepository")
            .finish_non_exhaustive()
    }
}

impl WordSetRepository {
    pub fn new(
        storage: Storage,
        locks: Result<BrowserLockService, BrowserLockError>,
        database: DatabaseService,
        dictionary: Dictionary,
        preferences: PreferencesStore,
        notifications: AppNotifications,
    ) -> Self {
        Self {
            storage,
            locks,
            database,
            dictionary,
            preferences,
            notifications,
        }
    }

    pub fn generate_id() -> Result<WordSetId, String> {
        let mut bytes = [0_u8; 16];
        getrandom::fill(&mut bytes).map_err(|error| format!("Cannot generate Word Set ID: {error}"))?;
        let id: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        id.parse()
    }

    fn dictionary(&self) -> Result<Database, String> {
        self.dictionary
            .database()
            .map_err(|error| error.to_string())
    }

    async fn validate_members(&self, sets: &[UserWordSet]) -> Result<(), String> {
        if sets.iter().all(|set| set.word_ids.is_empty()) {
            return validate(sets);
        }
        self.dictionary()?
            .validate_word_set_members(sets)
            .await
            .map_err(|error| error.to_string())
    }

    pub async fn read(&self) -> Result<Vec<UserWordSet>, String> {
        let store = self.clone();
        self.locked(move || async move { store.reconcile().await })
            .await
            .map_err(WordSetError::display_message)
    }

    pub async fn find(&self, id: &WordSetId) -> Result<UserWordSet, WordSetError> {
        let store = self.clone();
        self.locked(move || async move { store.reconcile().await })
            .await?
            .into_iter()
            .find(|set| &set.id == id)
            .ok_or(WordSetError::NotFound)
    }

    pub async fn export_database(&self) -> Result<Vec<u8>, String> {
        let store = self.clone();
        self.locked(move || async move {
            store.reconcile().await?;
            store
                .database
                .export_learning_database()
                .await
                .map_err(|error| error.to_string())
        })
        .await
        .map_err(WordSetError::display_message)
    }

    pub async fn write(
        &self,
        expected: Vec<UserWordSet>,
        replacement: Vec<UserWordSet>,
    ) -> Result<(), String> {
        validate(&replacement)?;
        let store = self.clone();
        self.locked(move || async move {
            let current = store.reconcile().await?;
            if current != expected {
                return Err("Word Sets changed; reload before retrying".into());
            }
            if store
                .preferences
                .recording_enabled()
                .map_err(|error| error.to_string())?
            {
                store
                    .replace_database(Some(current), Some(replacement))
                    .await?;
            } else {
                store.validate_members(&replacement).await?;
                store.write_local(&replacement)?;
            }
            store.publish_revision();
            Ok(())
        })
        .await
        .map_err(WordSetError::display_message)
    }

    pub async fn set_learning(&self, enabled: bool) -> Result<(), String> {
        let store = self.clone();
        let result = self
            .locked(move || async move {
                let current = store.reconcile().await?;
                let was_enabled = store
                    .preferences
                    .recording_enabled()
                    .map_err(|error| error.to_string())?;
                if was_enabled == enabled {
                    return Ok(());
                }
                if enabled {
                    let database = store.read_database().await?;
                    if database.as_ref().is_some_and(|sets| sets != &current) {
                        return Err(
                            "Conflicting database Word Sets; neither copy was replaced".into()
                        );
                    }
                    store.mark_transfer()?;
                    if database.is_none() {
                        store.replace_database(None, Some(current.clone())).await?;
                    }
                } else {
                    store.validate_members(&current).await?;
                    store.mark_transfer()?;
                    store.write_local(&current)?;
                }
                store
                    .preferences
                    .set_recording_enabled(enabled)
                    .map_err(|error| error.to_string())?;
                store.reconcile().await?;
                store.publish_revision();
                Ok(())
            })
            .await;
        self.notifications.recording.publish();
        self.notifications.word_sets.publish();
        result.map_err(WordSetError::display_message)
    }

    pub fn active_dictionary_set(&self) -> Option<WordSetId> {
        self.storage
            .get_item(ACTIVE_SET_KEY)
            .ok()
            .flatten()
            .and_then(|value| value.parse().ok())
    }

    pub fn set_active_dictionary_set(&self, id: Option<&WordSetId>) -> Result<(), String> {
        self.preferences
            .ensure_current()
            .map_err(|error| error.to_string())?;
        match id {
            Some(id) => self.storage.set_item(ACTIVE_SET_KEY, id.as_str()),
            None => self.storage.remove_item(ACTIVE_SET_KEY),
        }
        .map_err(|_| "Could not save the active Dictionary Word Set".to_owned())
    }

    pub fn notify_consumers(&self) {
        self.notifications.word_sets.publish();
    }

    async fn locked<T, F, Fut>(&self, task: F) -> Result<T, WordSetError>
    where
        T: 'static,
        F: FnOnce() -> Fut + 'static,
        Fut: Future<Output = Result<T, String>> + 'static,
    {
        let preferences = self.preferences.clone();
        let locks = self
            .locks
            .as_ref()
            .map_err(|error| WordSetError::Lock(error.clone()))?;
        locks
            .exclusive(LOCK_NAME, move || async move {
                preferences
                    .ensure_current()
                    .map_err(|error| WordSetError::Storage(error.to_string()))?;
                task().await.map_err(WordSetError::Storage)
            })
            .await
    }

    async fn reconcile(&self) -> Result<Vec<UserWordSet>, String> {
        let enabled = self
            .preferences
            .recording_enabled()
            .map_err(|error| error.to_string())?;
        let local = self.read_local()?;
        let pending = self
            .storage
            .get_item(TRANSFER_KEY)
            .map_err(service_message)?
            .is_some();
        if !enabled && !pending {
            return Ok(local.unwrap_or_default());
        }
        let database = self.read_database().await?;
        self.preferences
            .ensure_current()
            .map_err(|error| error.to_string())?;
        let sets = WordSetSnapshots::new(local.as_deref(), database.as_deref())
            .resolve()
            .map_err(|error| error.to_string())?;
        if enabled {
            if database.is_none() {
                self.mark_transfer()?;
                self.replace_database(None, Some(sets.clone())).await?;
            }
            if local.is_some() {
                self.preferences
                    .ensure_current()
                    .map_err(|error| error.to_string())?;
                self.storage.remove_item(KEY).map_err(service_message)?;
            }
        } else {
            if local.is_none() {
                self.validate_members(&sets).await?;
                self.write_local(&sets)?;
            }
            if database.is_some() {
                self.replace_database(database.clone(), None).await?;
            }
        }
        if pending || local.is_some() || database.is_none() {
            self.preferences
                .ensure_current()
                .map_err(|error| error.to_string())?;
            self.storage
                .remove_item(TRANSFER_KEY)
                .map_err(service_message)?;
        }
        Ok(sets)
    }

    fn read_local(&self) -> Result<Option<Vec<UserWordSet>>, String> {
        self.storage
            .get_item(KEY)
            .map_err(service_message)?
            .map(|raw| decode(&raw))
            .transpose()
    }

    fn write_local(&self, sets: &[UserWordSet]) -> Result<(), String> {
        self.preferences
            .ensure_current()
            .map_err(|error| error.to_string())?;
        validate(sets)?;
        let raw = serde_json::to_string(sets).map_err(|error| error.to_string())?;
        self.storage
            .set_item(KEY, &raw)
            .map_err(|_| "Could not save Word Sets".to_owned())?;
        if self.read_local()?.as_deref() != Some(sets) {
            return Err("Local Word Set read-back mismatch".into());
        }
        Ok(())
    }

    fn mark_transfer(&self) -> Result<(), String> {
        self.preferences
            .ensure_current()
            .map_err(|error| error.to_string())?;
        self.storage
            .set_item(TRANSFER_KEY, "pending")
            .map_err(service_message)
    }

    fn publish_revision(&self) {
        if let Err(error) = self.preferences.ensure_current() {
            log::warn!("Skipping obsolete Word Set notification: {error}");
            return;
        }
        match Self::generate_id().and_then(|revision| {
            self.storage
                .set_item(REVISION_KEY, revision.as_str())
                .map_err(service_message)
        }) {
            Ok(()) => {}
            Err(error) => log::warn!("Word Sets committed but change notification failed: {error}"),
        }
    }

    async fn read_database(&self) -> Result<Option<Vec<UserWordSet>>, String> {
        self.database
            .read_word_sets()
            .await
            .map_err(|error| error.to_string())
    }

    async fn replace_database(
        &self,
        expected: Option<Vec<UserWordSet>>,
        replacement: Option<Vec<UserWordSet>>,
    ) -> Result<(), String> {
        self.preferences
            .ensure_current()
            .map_err(|error| error.to_string())?;
        let dictionary = self.dictionary()?;
        let change = ReplaceWordSets {
            expected,
            replacement,
        };
        dictionary
            .replace_word_sets(&self.database, change)
            .await
            .map_err(|error| error.to_string())?;
        self.preferences
            .ensure_current()
            .map_err(|error| error.to_string())
    }
}
