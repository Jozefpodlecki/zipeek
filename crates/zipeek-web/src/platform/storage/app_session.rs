use std::future::Future;
use thiserror::Error;
use web_sys::{EventTarget, Navigator};
use zipeek_browser::storage::{BrowserLockError, BrowserLockService, LockManager};

pub const APP_STORAGE_SESSION: &str = "zipeek-app-storage-session";
const APP_STORAGE_GATE: &str = "zipeek-app-storage-gate";

#[derive(Debug, Error)]
pub enum AppStorageError {
    #[error("Close other Zipeek tabs or windows before clearing personal data")]
    OtherWindowsOpen,
    #[error(transparent)]
    Lock(#[from] BrowserLockError),
    #[error("App storage reset failed: {0}")]
    Reset(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct AppStorageSession(BrowserLockService);

impl AppStorageSession {
    pub fn new(navigator: &Navigator) -> Result<Self, AppStorageError> {
        let manager = LockManager::from_navigator(navigator)?;
        Ok(Self(BrowserLockService::new(manager)))
    }

    pub async fn acquire(&self, target: &EventTarget) -> Result<(), AppStorageError> {
        let locks = self.0.clone();
        let target = target.clone();
        self.0
            .exclusive(APP_STORAGE_GATE, move || async move {
                locks
                    .hold_shared_until_pagehide(APP_STORAGE_SESSION, &target)
                    .await?;
                Ok(())
            })
            .await
    }

    pub async fn with_single_window<T, E, F, Fut>(&self, operation: F) -> Result<T, E>
    where
        T: 'static,
        E: From<AppStorageError> + From<BrowserLockError> + 'static,
        F: FnOnce() -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        let locks = self.0.clone();
        self.0
            .exclusive(APP_STORAGE_GATE, move || async move {
                if locks.held_count(APP_STORAGE_SESSION).await? != 1 {
                    return Err(E::from(AppStorageError::OtherWindowsOpen));
                }
                operation().await
            })
            .await
    }

    pub fn optional(navigator: &Navigator) -> Result<Option<Self>, AppStorageError> {
        match Self::new(navigator) {
            Ok(session) => Ok(Some(session)),
            Err(AppStorageError::Lock(BrowserLockError::Unavailable)) => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub async fn try_exclusive<F, Fut>(&self, operation: F) -> Result<(), AppStorageError>
    where
        F: FnOnce() -> Fut + 'static,
        Fut: Future<Output = Result<(), AppStorageError>> + 'static,
    {
        let locks = self.0.clone();
        self.0
            .exclusive(APP_STORAGE_GATE, move || async move {
                match locks.try_exclusive(APP_STORAGE_SESSION, operation).await {
                    Err(AppStorageError::Lock(BrowserLockError::Busy)) => {
                        Err(AppStorageError::OtherWindowsOpen)
                    }
                    result => result,
                }
            })
            .await
    }
}
