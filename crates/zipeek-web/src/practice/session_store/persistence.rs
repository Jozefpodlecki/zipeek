use crate::platform::storage::StorageGeneration;
use crate::practice::history::capture_incremental_rounds;
use crate::practice::observations::{reconcile, reconcile_progress};
use js_sys::Object;
use std::future::Future;
use zipeek_db::wasm::{BrowserLockError, BrowserLockService, JsInteropError};

use crate::shared::notifications::Notifications;
use std::fmt::{Debug, Formatter, Result as FmtResult};

use super::codec::decode_stored_session;
use super::inventory::{
    PracticeSessionInventory, completed_removal_allowed, ensure_new_session_allowed,
    inventory_keys_match,
};
use super::{
    MAX_STORED_SESSION_BYTES, PracticeSession, PracticeSessionError, SESSION_KEY_PREFIX,
    session_storage_key,
};
use web_sys::Storage;

const LOCK_NAME: &str = "zipeek-practice-session-repository";
const GENERATION_LOCK_NAME: &str = "zipeek-practice-generation";

#[derive(Clone, Copy)]
enum MutationKind {
    Save,
    Progress,
}

#[derive(Clone)]
pub struct PracticeSessionStore {
    storage: Storage,
    notifications: Notifications,
    generation: Option<StorageGeneration>,
    locks: Result<BrowserLockService, BrowserLockError>,
}

impl PartialEq for PracticeSessionStore {
    fn eq(&self, other: &Self) -> bool {
        Object::is(self.storage.as_ref(), other.storage.as_ref())
            && self.notifications == other.notifications
            && self.generation == other.generation
            && self.locks == other.locks
    }
}

impl Debug for PracticeSessionStore {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter
            .debug_struct("PracticeSessionStore")
            .finish_non_exhaustive()
    }
}

impl PracticeSessionStore {
    pub fn new(
        storage: Storage,
        notifications: Notifications,
        generation: Option<StorageGeneration>,
        locks: Result<BrowserLockService, BrowserLockError>,
    ) -> Self {
        Self {
            storage,
            notifications,
            generation,
            locks,
        }
    }

    async fn locked<T, F, Fut>(&self, operation: F) -> Result<T, PracticeSessionError>
    where
        T: 'static,
        F: FnOnce() -> Fut + 'static,
        Fut: Future<Output = Result<T, PracticeSessionError>> + 'static,
    {
        let locks = self.lock_service()?;
        let store = self.clone();
        locks
            .exclusive(LOCK_NAME, move || async move {
                store.ensure_current()?;
                operation().await
            })
            .await
    }

    fn ensure_current(&self) -> Result<(), PracticeSessionError> {
        if let Some(generation) = &self.generation {
            generation
                .ensure_current()
                .map_err(|error| PracticeSessionError::Storage(error.to_string()))?;
        }
        Ok(())
    }

    fn lock_service(&self) -> Result<&BrowserLockService, PracticeSessionError> {
        self.locks
            .as_ref()
            .map_err(|error| PracticeSessionError::Lock(error.clone()))
    }

    pub async fn with_generation<T, F, Fut>(&self, operation: F) -> Result<T, PracticeSessionError>
    where
        T: 'static,
        F: FnOnce() -> Fut + 'static,
        Fut: Future<Output = Result<T, PracticeSessionError>> + 'static,
    {
        let store = self.clone();
        self.lock_service()?
            .exclusive(GENERATION_LOCK_NAME, move || async move {
                store.ensure_current()?;
                operation().await
            })
            .await
    }

    pub async fn create(&self, session: &PracticeSession) -> Result<(), PracticeSessionError> {
        let store = self.clone();
        let session = session.clone();
        self.locked(move || async move { store.create_locked(&session) })
            .await
    }

    pub async fn save(&self, session: &PracticeSession) -> Result<(), PracticeSessionError> {
        let store = self.clone();
        let session = session.clone();
        self.locked(move || async move { store.save_locked(&session) })
            .await
    }

    pub async fn submit_saved<T, F, Fut>(
        &self,
        id: &str,
        submit: F,
    ) -> Result<T, PracticeSessionError>
    where
        T: 'static,
        F: FnOnce(PracticeSession) -> Fut + 'static,
        Fut: Future<Output = Result<T, PracticeSessionError>> + 'static,
    {
        let store = self.clone();
        let id = id.to_owned();
        self.locked(move || async move {
            let saved = store.load(&id)?;
            submit(saved).await
        })
        .await
    }

    pub async fn discard_after<F, Fut>(
        &self,
        expected: &PracticeSession,
        submit: F,
    ) -> Result<(), PracticeSessionError>
    where
        F: FnOnce(PracticeSession) -> Fut + 'static,
        Fut: Future<Output = Result<(), PracticeSessionError>> + 'static,
    {
        let store = self.clone();
        let expected = expected.clone();
        self.locked(move || async move {
            let stored = store.load(&expected.id)?;
            if stored != expected {
                return Err(PracticeSessionError::OutOfDate);
            }
            submit(stored).await?;
            store.ensure_current()?;
            store.discard_locked(&expected)
        })
        .await
    }

    pub async fn clear_invalid_sessions(&self) -> Result<usize, PracticeSessionError> {
        let store = self.clone();
        self.locked(move || async move { store.clear_invalid_sessions_locked() })
            .await
    }

    pub async fn restore(&self, id: &str) -> Result<PracticeSession, PracticeSessionError> {
        let store = self.clone();
        let owned_id = id.to_owned();
        let recovery = self
            .lock_service()?
            .try_exclusive(GENERATION_LOCK_NAME, move || async move {
                store.restore_locked(&owned_id, true).await
            })
            .await;
        match recovery {
            Err(PracticeSessionError::Lock(BrowserLockError::Busy)) => {
                self.restore_locked(id, false).await
            }
            result => result,
        }
    }

    async fn restore_locked(
        &self,
        id: &str,
        recover_generation: bool,
    ) -> Result<PracticeSession, PracticeSessionError> {
        let store = self.clone();
        let id = id.to_owned();
        self.locked(move || async move {
            let mut session = store.load(&id)?;
            store.reconcile_observations(&session)?;
            if session.is_completed() {
                return Ok(session);
            }
            if recover_generation && session.recover_interrupted_generation() {
                store.save_locked(&session)?;
            }
            if session.start_current()? {
                session.revision = session
                    .revision
                    .checked_add(1)
                    .ok_or(PracticeSessionError::OutOfDate)?;
                store.save_locked(&session)?;
            }
            Ok(session)
        })
        .await
    }

    pub async fn update<F>(
        &self,
        id: &str,
        operation: F,
    ) -> Result<PracticeSession, PracticeSessionError>
    where
        F: FnOnce(&mut PracticeSession) -> Result<bool, PracticeSessionError> + 'static,
    {
        self.update_with(id, operation, MutationKind::Save).await
    }

    pub async fn update_progress<F>(
        &self,
        id: &str,
        operation: F,
    ) -> Result<PracticeSession, PracticeSessionError>
    where
        F: FnOnce(&mut PracticeSession) -> Result<bool, PracticeSessionError> + 'static,
    {
        self.update_with(id, operation, MutationKind::Progress)
            .await
    }

    async fn update_with<F>(
        &self,
        id: &str,
        operation: F,
        kind: MutationKind,
    ) -> Result<PracticeSession, PracticeSessionError>
    where
        F: FnOnce(&mut PracticeSession) -> Result<bool, PracticeSessionError> + 'static,
    {
        let store = self.clone();
        let id = id.to_owned();
        self.locked(move || async move {
            let mut session = store.load(&id)?;
            let previous_current = session.current;
            if operation(&mut session)? {
                match kind {
                    MutationKind::Save => store.save_locked(&session)?,
                    MutationKind::Progress => {
                        if session.submits_incrementally() && session.current > previous_current {
                            capture_incremental_rounds(
                                &store.storage,
                                &mut session,
                                previous_current,
                            )?;
                        }
                        store.record_progress_locked(&session)?;
                    }
                }
            } else if matches!(kind, MutationKind::Progress) {
                store.reconcile_observations(&session)?;
            }
            Ok(session)
        })
        .await
    }

    pub async fn finalize<T, F, Fut>(
        &self,
        expected: &PracticeSession,
        commit: F,
    ) -> Result<T, PracticeSessionError>
    where
        T: 'static,
        F: FnOnce() -> Fut + 'static,
        Fut: Future<Output = Result<T, PracticeSessionError>> + 'static,
    {
        let store = self.clone();
        let expected = expected.clone();
        self.locked(move || async move {
            let stored = store.load(&expected.id)?;
            completed_removal_allowed(&stored, &expected)?;
            store.reconcile_observations(&stored)?;
            let result = commit().await?;
            store.ensure_current()?;
            store.remove_completed_locked(&expected)?;
            Ok(result)
        })
        .await
    }

    fn inventory_keys(&self) -> Result<Vec<String>, PracticeSessionError> {
        let count = self
            .storage
            .length()
            .map_err(|error| JsInteropError::new("Enumerating Practice sessions", error))?;
        let mut keys = Vec::with_capacity(count as usize);
        for index in 0..count {
            let key = self
                .storage
                .key(index)
                .map_err(|error| JsInteropError::new("Reading Practice session key", error))?
                .ok_or(PracticeSessionError::OutOfDate)?;
            keys.push(key);
        }
        keys.sort_unstable();
        keys.dedup();
        if keys.len() != count as usize {
            return Err(PracticeSessionError::OutOfDate);
        }
        Ok(keys)
    }

    pub fn recoverable_sessions(&self) -> Result<PracticeSessionInventory, PracticeSessionError> {
        let keys = self.inventory_keys()?;
        let mut inventory = PracticeSessionInventory::default();
        for key in &keys {
            let Some(id) = key.strip_prefix(SESSION_KEY_PREFIX) else {
                continue;
            };
            let raw = self
                .storage
                .get_item(key)
                .map_err(|error| JsInteropError::new("Reading Practice session", error))?
                .ok_or(PracticeSessionError::OutOfDate)?;
            match decode_stored_session(id, &raw) {
                Ok(session) => inventory.sessions.push(session),
                Err(_) => {
                    inventory.invalid_records += 1;
                    inventory.invalid_ids.push(id.to_owned());
                }
            }
        }
        inventory_keys_match(&keys, &self.inventory_keys()?)?;
        inventory.sessions.sort_by(|left, right| {
            right
                .is_completed()
                .cmp(&left.is_completed())
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(inventory)
    }

    pub fn load(&self, id: &str) -> Result<PracticeSession, PracticeSessionError> {
        let key = session_storage_key(id)?;
        let raw = self
            .storage
            .get_item(&key)
            .map_err(|error| JsInteropError::new("Reading Practice session", error))?
            .ok_or(PracticeSessionError::NotFound)?;
        decode_stored_session(id, &raw)
    }

    fn create_locked(&self, session: &PracticeSession) -> Result<(), PracticeSessionError> {
        session.validate()?;
        let key = session_storage_key(&session.id)?;
        if self
            .storage
            .get_item(&key)
            .map_err(|error| JsInteropError::new("Reading Practice session", error))?
            .is_some()
        {
            return Err(PracticeSessionError::OutOfDate);
        }
        let inventory = self.recoverable_sessions()?;
        ensure_new_session_allowed(&inventory)?;
        self.write(session)
    }

    fn save_locked(&self, session: &PracticeSession) -> Result<(), PracticeSessionError> {
        session.validate()?;
        let stored = self.load(&session.id)?;
        if stored.revision.checked_add(1) != Some(session.revision)
            || stored.sentences != session.sentences
            || stored.recognition_policy != session.recognition_policy
            || stored.evidence_submission != session.evidence_submission
            || stored.session_mode != session.session_mode
            || session.current < stored.current
            || session.steps.get(..stored.current) != stored.steps.get(..stored.current)
        {
            return Err(PracticeSessionError::OutOfDate);
        }
        self.write(session)
    }

    fn reconcile_observations(
        &self,
        session: &PracticeSession,
    ) -> Result<(), PracticeSessionError> {
        reconcile(&self.storage, session)
    }

    fn record_progress_locked(
        &self,
        session: &PracticeSession,
    ) -> Result<(), PracticeSessionError> {
        self.save_locked(session)?;
        reconcile_progress(&self.storage, session)
    }

    fn remove_completed_locked(
        &self,
        session: &PracticeSession,
    ) -> Result<(), PracticeSessionError> {
        session.validate()?;
        let stored = self.load(&session.id)?;
        completed_removal_allowed(&stored, session)?;
        self.storage
            .remove_item(&session_storage_key(&session.id)?)
            .map_err(|error| JsInteropError::new("Removing Practice session", error))?;
        self.notifications.publish();
        Ok(())
    }

    fn write(&self, session: &PracticeSession) -> Result<(), PracticeSessionError> {
        self.ensure_current()?;
        let json = serde_json::to_string(session)
            .map_err(|_| PracticeSessionError::InvalidStoredSession)?;
        let key = session_storage_key(&session.id)?;
        if json.len() > MAX_STORED_SESSION_BYTES {
            return Err(PracticeSessionError::InvalidStoredSession);
        }
        self.storage
            .set_item(&key, &json)
            .map_err(|error| JsInteropError::new("Saving Practice session", error))?;
        self.notifications.publish();
        Ok(())
    }

    fn discard_locked(&self, expected: &PracticeSession) -> Result<(), PracticeSessionError> {
        let stored = self.load(&expected.id)?;
        if &stored != expected {
            return Err(PracticeSessionError::OutOfDate);
        }
        let key = session_storage_key(&expected.id)?;
        self.storage
            .remove_item(&key)
            .map_err(|error| JsInteropError::new("Removing Practice session", error))?;
        self.notifications.publish();
        Ok(())
    }

    fn clear_invalid_sessions_locked(&self) -> Result<usize, PracticeSessionError> {
        let inventory = self.recoverable_sessions()?;
        for id in &inventory.invalid_ids {
            self.clear_invalid_record_key(id)?;
        }
        Ok(inventory.invalid_ids.len())
    }

    fn clear_invalid_record_key(&self, id: &str) -> Result<(), PracticeSessionError> {
        let key = format!("{SESSION_KEY_PREFIX}{id}");
        match self
            .storage
            .get_item(&key)
            .map_err(|error| JsInteropError::new("Reading Practice session", error))?
        {
            None => Ok(()),
            Some(raw) if decode_stored_session(id, &raw).is_ok() => {
                Err(PracticeSessionError::OutOfDate)
            }
            Some(_) => {
                self.storage
                    .remove_item(&key)
                    .map_err(|error| JsInteropError::new("Removing Practice session", error))?;
                self.notifications.publish();
                Ok(())
            }
        }
    }
}
