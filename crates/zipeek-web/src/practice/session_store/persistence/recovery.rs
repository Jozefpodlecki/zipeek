use zipeek_application::practice::session::{PracticeSession, restore_session};
use zipeek_browser::storage::BrowserLockError;

use super::super::PracticeSessionError;
use super::{PracticeSessionStore, transaction::GENERATION_LOCK_NAME};

impl PracticeSessionStore {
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
        self.locked(move || async move { restore_session(&store, &id, recover_generation) })
            .await
    }
}
