use std::future::Future;
use zipeek_browser::storage::BrowserLockService;
use super::super::PracticeSessionError;
use super::PracticeSessionStore;

const LOCK_NAME: &str = "zipeek-practice-session-repository";
pub(super) const GENERATION_LOCK_NAME: &str = "zipeek-practice-generation";

impl PracticeSessionStore {
    pub(super) async fn locked<T, F, Fut>(&self, operation: F) -> Result<T, PracticeSessionError>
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

    pub(super) fn ensure_current(&self) -> Result<(), PracticeSessionError> {
        if let Some(generation) = &self.generation {
            generation
                .ensure_current()
                .map_err(|error| PracticeSessionError::Storage(error.to_string()))?;
        }
        Ok(())
    }

    pub(super) fn lock_service(&self) -> Result<&BrowserLockService, PracticeSessionError> {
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
}
