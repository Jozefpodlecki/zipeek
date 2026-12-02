use std::{cell::RefCell, future::Future, rc::Rc};

use js_sys::Promise;
use wasm_bindgen::{JsValue, closure::Closure};
use wasm_bindgen_futures::future_to_promise;
use web_sys::{Document, Storage};
use zipeek_db::{wasm::PersonalLearningHistory, word_sets::{ReplaceWordSets, validate}};
use zipeek_services::database::DatabaseService;

use crate::preferences::PreferencesService;
use super::{app_reset::browser, database::backend::{self, DatabaseBackend}, notifications::AppNotifications, word_sets::{self, UserWordSet, WordSetId}};

const TRANSFER_KEY: &str = "zipeek.word_sets_transfer_pending.v1";
pub(crate) const REVISION_KEY: &str = "zipeek.word_sets_revision.v1";
const LOCK_NAME: &str = "zipeek-word-sets-repository";

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WordSetRepository {
    storage: Storage,
    document: Document,
    database: DatabaseService,
    preferences: PreferencesService,
    notifications: AppNotifications,
}

impl WordSetRepository {
    pub(crate) fn new(storage: Storage, document: Document, database: DatabaseService, preferences: PreferencesService, notifications: AppNotifications) -> Self {
        Self { storage, document, database, preferences, notifications }
    }

    pub(crate) async fn read(&self) -> Result<Vec<UserWordSet>, String> {
        let store = self.clone();
        self.locked(move || async move { store.reconcile().await }).await
    }

    pub(crate) async fn export_database(&self) -> Result<Vec<u8>, String> {
        let store = self.clone();
        self.locked(move || async move {
            store.reconcile().await?;
            match backend::selected()? {
                DatabaseBackend::Native => store.database.export_learning_database().await.map_err(|error| error.to_string()),
                DatabaseBackend::Browser => PersonalLearningHistory::new(store.document.clone()).export_snapshot().await.map_err(|error| error.to_string()),
            }
        }).await
    }

    pub(crate) async fn write(&self, expected: Vec<UserWordSet>, replacement: Vec<UserWordSet>) -> Result<(), String> {
        validate(&replacement)?;
        let store = self.clone();
        self.locked(move || async move {
            let current = store.reconcile().await?;
            if current != expected { return Err("Word Sets changed; reload before retrying".into()); }
            if store.preferences.recording_enabled()? {
                store.replace_database(Some(current), Some(replacement)).await?;
            } else {
                store.write_local(&replacement)?;
            }
            store.publish_revision();
            Ok(())
        }).await
    }

    pub(crate) async fn set_learning(&self, enabled: bool) -> Result<(), String> {
        let store = self.clone();
        let result = self.locked(move || async move {
            let current = store.reconcile().await?;
            let was_enabled = store.preferences.recording_enabled()?;
            if was_enabled == enabled { return Ok(()); }
            if enabled {
                let database = store.read_database().await?;
                if database.as_ref().is_some_and(|sets| sets != &current) {
                    return Err("Conflicting database Word Sets; neither copy was replaced".into());
                }
                store.mark_transfer()?;
                if database.is_none() { store.replace_database(None, Some(current.clone())).await?; }
            } else {
                store.mark_transfer()?;
                store.write_local(&current)?;
            }
            store.preferences.set_recording_enabled(enabled)?;
            store.reconcile().await?;
            store.publish_revision();
            Ok(())
        }).await;
        self.notifications.recording.publish();
        self.notifications.word_sets.publish();
        result
    }

    pub(crate) fn active_dictionary_set(&self) -> Option<WordSetId> {
        word_sets::active_dictionary_set(&self.storage)
    }

    pub(crate) fn set_active_dictionary_set(&self, id: Option<&WordSetId>) -> Result<(), String> {
        word_sets::set_active_dictionary_set(&self.storage, id)
    }

    pub(crate) fn notify_consumers(&self) {
        self.notifications.word_sets.publish();
    }

    async fn locked<T, F, Fut>(&self, task: F) -> Result<T, String>
    where T: 'static, F: FnOnce() -> Fut + 'static, Fut: Future<Output = Result<T, String>> + 'static {
        let window = self.document.default_view().ok_or("Word Set storage window unavailable")?;
        let locks = browser::property(window.navigator().as_ref(), "locks")?;
        if !locks.is_object() { return Err("Word Sets require browser storage locking support".into()); }
        let mut task = Some(task);
        let output = Rc::new(RefCell::new(None));
        let result_slot = output.clone();
        let callback = Closure::<dyn FnMut(JsValue) -> Promise>::new(move |lock: JsValue| {
            let Some(task) = task.take().filter(|_| !lock.is_null() && !lock.is_undefined()) else {
                return Promise::reject(&JsValue::from_str("Word Set lock unavailable"));
            };
            let result_slot = result_slot.clone();
            future_to_promise(async move {
                let result = task().await;
                *result_slot.borrow_mut() = Some(result);
                Ok(JsValue::UNDEFINED)
            })
        });
        let promise = browser::call(&locks, "request", &[JsValue::from_str(LOCK_NAME), callback.as_ref().clone()])?;
        browser::wait(promise).await?;
        let result = output.borrow_mut().take().ok_or("Word Set operation returned no result")?;
        result
    }

    async fn reconcile(&self) -> Result<Vec<UserWordSet>, String> {
        let enabled = self.preferences.recording_enabled()?;
        let local = self.read_local()?;
        let pending = self.storage.get_item(TRANSFER_KEY).map_err(zipeek_services::message)?.is_some();
        if !enabled && !pending { return Ok(local.unwrap_or_default()); }
        let database = self.read_database().await?;
        let sets = choose_snapshot(local.as_ref(), database.as_ref())?;
        if enabled {
            if database.is_none() {
                self.mark_transfer()?;
                self.replace_database(None, Some(sets.clone())).await?;
            }
            if local.is_some() { self.storage.remove_item(word_sets::KEY).map_err(zipeek_services::message)?; }
        } else {
            if local.is_none() { self.write_local(&sets)?; }
            if database.is_some() { self.replace_database(database.clone(), None).await?; }
        }
        if pending || local.is_some() || database.is_none() {
            self.storage.remove_item(TRANSFER_KEY).map_err(zipeek_services::message)?;
        }
        Ok(sets)
    }

    fn read_local(&self) -> Result<Option<Vec<UserWordSet>>, String> {
        self.storage.get_item(word_sets::KEY).map_err(zipeek_services::message)?
            .map(|raw| word_sets::decode(&raw)).transpose()
    }

    fn write_local(&self, sets: &[UserWordSet]) -> Result<(), String> {
        word_sets::write(&self.storage, sets)?;
        if self.read_local()?.as_deref() != Some(sets) { return Err("Local Word Set read-back mismatch".into()); }
        Ok(())
    }

    fn mark_transfer(&self) -> Result<(), String> {
        self.storage.set_item(TRANSFER_KEY, "pending").map_err(zipeek_services::message)
    }

    fn publish_revision(&self) {
        match word_sets::generate_id().and_then(|revision| self.storage.set_item(REVISION_KEY, revision.as_str()).map_err(zipeek_services::message)) {
            Ok(()) => {},
            Err(error) => log::warn!("Word Sets committed but change notification failed: {error}"),
        }
    }

    async fn read_database(&self) -> Result<Option<Vec<UserWordSet>>, String> {
        match backend::selected()? {
            DatabaseBackend::Native => self.database.read_word_sets().await.map_err(|error| error.to_string()),
            DatabaseBackend::Browser => PersonalLearningHistory::new(self.document.clone()).word_sets().await.map_err(|error| error.to_string()),
        }
    }

    async fn replace_database(&self, expected: Option<Vec<UserWordSet>>, replacement: Option<Vec<UserWordSet>>) -> Result<(), String> {
        let change = ReplaceWordSets { expected, replacement };
        match backend::selected()? {
            DatabaseBackend::Native => self.database.replace_word_sets(change).await.map_err(|error| error.to_string()),
            DatabaseBackend::Browser => PersonalLearningHistory::new(self.document.clone()).replace_word_sets(change).await.map_err(|error| error.to_string()),
        }
    }
}

fn choose_snapshot(local: Option<&Vec<UserWordSet>>, database: Option<&Vec<UserWordSet>>) -> Result<Vec<UserWordSet>, String> {
    match (local, database) {
        (Some(local), Some(database)) if local != database => Err("Conflicting Word Set copies; both were preserved".into()),
        (Some(sets), _) | (_, Some(sets)) => Ok(sets.clone()),
        (None, None) => Ok(Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_accepts_only_identical_copies() {
        let sets = vec![UserWordSet { id: "0123456789abcdef0123456789abcdef".parse().unwrap(), name: "Saved".into(), word_ids: vec![1], source: None }];
        assert_eq!(choose_snapshot(Some(&sets), None).unwrap(), sets);
        assert_eq!(choose_snapshot(None, Some(&sets)).unwrap(), sets);
        assert_eq!(choose_snapshot(Some(&sets), Some(&sets)).unwrap(), sets);
        assert!(choose_snapshot(Some(&sets), Some(&vec![])).is_err());
    }
}
