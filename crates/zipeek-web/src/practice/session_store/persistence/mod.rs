use js_sys::Object;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use web_sys::Storage;
use zipeek_application::notifications::Notifications;
use zipeek_browser::storage::StorageGeneration;
use zipeek_browser::storage::{BrowserLockError, BrowserLockService};

mod inventory;
mod mutation;
mod outbox;
mod recording;
mod recovery;
mod storage;
mod submission;
mod transaction;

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
}
