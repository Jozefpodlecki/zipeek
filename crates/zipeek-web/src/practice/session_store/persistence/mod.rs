use js_sys::Object;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::{cell::Cell, rc::Rc};
use web_sys::Storage;
use zipeek_application::notifications::Notifications;
use zipeek_browser::storage::StorageGeneration;
use zipeek_browser::storage::*;
use zipeek_services::preferences::PreferencesStore;
use zipeek_services::window::{SessionAdmission, WindowService};

mod inventory;
mod mutation;
mod outbox;
mod recording;
mod recovery;
mod retention;
mod storage;
mod submission;
mod transaction;

#[derive(Clone)]
pub struct PracticeSessionStore {
    storage: Storage,
    preferences: PreferencesStore,
    windows: WindowService,
    lease: Rc<Cell<Option<u64>>>,
    notifications: Notifications,
    generation: Option<StorageGeneration>,
    locks: Result<BrowserLockService, BrowserLockError>,
}

impl PartialEq for PracticeSessionStore {
    fn eq(&self, other: &Self) -> bool {
        Object::is(self.storage.as_ref(), other.storage.as_ref())
            && self.preferences == other.preferences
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
        preferences: PreferencesStore,
        windows: WindowService,
        notifications: Notifications,
        generation: Option<StorageGeneration>,
        locks: Result<BrowserLockService, BrowserLockError>,
    ) -> Self {
        Self {
            storage,
            preferences,
            windows,
            lease: Rc::new(Cell::new(None)),
            notifications,
            generation,
            locks,
        }
    }

    pub async fn acquire_session(
        &self,
        id: &str,
    ) -> Result<Option<u64>, super::PracticeSessionError> {
        if !self.windows.supports_additional_windows() {
            return Ok(None);
        }
        match self
            .windows
            .acquire_practice(id)
            .await
            .map_err(|error| super::PracticeSessionError::Storage(error.to_string()))?
        {
            SessionAdmission::Acquired { token } => {
                self.lease
                    .set(Some(self.lease.get().unwrap_or(0).max(token)));
                Ok(Some(token))
            }
            SessionAdmission::Conflict => Err(super::PracticeSessionError::ActiveInAnotherWindow),
        }
    }

    async fn ensure_session_access(&self, id: &str) -> Result<(), super::PracticeSessionError> {
        if self.windows.supports_additional_windows()
            && !self
                .windows
                .can_mutate_practice(id, self.lease.get())
                .await
                .map_err(|error| super::PracticeSessionError::Storage(error.to_string()))?
        {
            return Err(super::PracticeSessionError::ActiveInAnotherWindow);
        }
        Ok(())
    }

    pub fn release_session(
        &self,
    ) -> impl std::future::Future<Output = Result<(), super::PracticeSessionError>> + 'static {
        let store = self.clone();
        let lease = self.lease.get();
        async move { store.release_lease(lease).await }
    }

    pub(crate) async fn release_lease(
        &self,
        lease: Option<u64>,
    ) -> Result<(), super::PracticeSessionError> {
        if let Some(token) = lease {
            self.windows
                .release_practice(token)
                .await
                .map_err(|error| super::PracticeSessionError::Storage(error.to_string()))?;
            if self.lease.get() == Some(token) {
                self.lease.set(None);
            }
        }
        Ok(())
    }
}
