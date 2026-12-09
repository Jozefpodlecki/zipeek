use super::super::{PracticeSessionError};
use zipeek_application::practice::session::{PracticeSession};
use super::PracticeSessionStore;
use crate::practice::history::capture_incremental_rounds;
use crate::practice::observations::{reconcile, reconcile_progress};

#[derive(Clone, Copy)]
enum MutationKind { Save, Progress }

impl PracticeSessionStore {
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
                    MutationKind::Save => session = store.save_locked(&session)?,
                    MutationKind::Progress => {
                        if session.submits_incrementally() && session.current > previous_current {
                            capture_incremental_rounds(
                                &store.storage,
                                &mut session,
                                previous_current,
                            )?;
                        }
                        session = store.record_progress_locked(&session)?;
                    }
                }
            } else if matches!(kind, MutationKind::Progress) {
                store.reconcile_observations(&session)?;
            }
            Ok(session)
        })
        .await
    }

    pub(super) fn reconcile_observations(
        &self,
        session: &PracticeSession,
    ) -> Result<(), PracticeSessionError> {
        reconcile(&self.storage, session)
    }

    fn record_progress_locked(
        &self,
        session: &PracticeSession,
    ) -> Result<PracticeSession, PracticeSessionError> {
        let saved = self.save_locked(session)?;
        reconcile_progress(&self.storage, &saved)?;
        Ok(saved)
    }
}
