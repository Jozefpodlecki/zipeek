use zipeek_application::practice::observations::ObservationScope;
use zipeek_application::practice::session::*;
use zipeek_pedagogy::learning::LearningTime;

use super::super::PracticeSessionError;
use super::PracticeSessionStore;
use crate::practice::observations::*;

impl PracticeSessionStore {
    pub async fn update<F>(
        &self,
        id: &str,
        operation: F,
    ) -> Result<PracticeSession, PracticeSessionError>
    where
        F: FnOnce(&mut PracticeSession) -> Result<bool, PracticeSessionError> + 'static,
    {
        self.update_with(id, operation, SessionMutationKind::Save)
            .await
    }

    pub async fn update_progress<F>(
        &self,
        id: &str,
        operation: F,
    ) -> Result<PracticeSession, PracticeSessionError>
    where
        F: FnOnce(&mut PracticeSession) -> Result<bool, PracticeSessionError> + 'static,
    {
        self.update_with(id, operation, SessionMutationKind::Progress)
            .await
    }

    async fn update_with<F>(
        &self,
        id: &str,
        operation: F,
        kind: SessionMutationKind,
    ) -> Result<PracticeSession, PracticeSessionError>
    where
        F: FnOnce(&mut PracticeSession) -> Result<bool, PracticeSessionError> + 'static,
    {
        let store = self.clone();
        let id = id.to_owned();
        let saved = self
            .locked(move || async move {
                store.ensure_session_access(&id).await?;
                mutate_session(&store, &id, kind, operation)
            })
            .await?;
        Ok(saved)
    }

    pub(super) fn reconcile_observations(
        &self,
        session: &PracticeSession,
    ) -> Result<(), PracticeSessionError> {
        self.ensure_current()?;
        reconcile(
            &self.storage,
            &self.preferences,
            session,
            self.generation.as_ref(),
        )
    }
}

impl SessionMutationPort for PracticeSessionStore {
    type Error = PracticeSessionError;

    fn load_session(&self, id: &str) -> Result<PracticeSession, Self::Error> {
        self.load(id)
    }

    fn save_session(&self, session: &PracticeSession) -> Result<PracticeSession, Self::Error> {
        self.save_locked(session)
    }

    fn recording_enabled(&self) -> Result<bool, Self::Error> {
        self.recording_enabled()
    }

    fn capture_time(&self, timestamp: i64) -> Result<LearningTime, Self::Error> {
        self.capture_time(timestamp)
    }

    fn reconcile_session(
        &self,
        session: &PracticeSession,
        scope: ObservationScope,
    ) -> Result<(), Self::Error> {
        self.ensure_current()?;
        match scope {
            ObservationScope::Completed => self.reconcile_observations(session),
            ObservationScope::Latest => reconcile_progress(
                &self.storage,
                &self.preferences,
                session,
                self.generation.as_ref(),
            ),
        }
    }
}
