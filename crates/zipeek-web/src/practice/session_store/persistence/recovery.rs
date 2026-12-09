use super::super::{PracticeSession, PracticeSessionError};
use super::transaction::GENERATION_LOCK_NAME;
use super::PracticeSessionStore;
use zipeek_db::wasm::BrowserLockError;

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
        self.locked(move || async move {
            let mut session = store.load(&id)?;
            store.reconcile_observations(&session)?;
            if session.is_completed() {
                return Ok(session);
            }
            if recover_generation && session.recover_interrupted_generation() {
                session = store.save_locked(&session)?;
            }
            if session.start_current()? {
                session.revision = session
                    .revision
                    .checked_add(1)
                    .ok_or(PracticeSessionError::OutOfDate)?;
                session = store.save_locked(&session)?;
            }
            Ok(session)
        })
        .await
    }
}
