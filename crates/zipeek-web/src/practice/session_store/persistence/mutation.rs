use zipeek_application::practice::observations::ObservationScope;
use zipeek_application::practice::session::{
    PracticeSession, RecordingPreference, SessionMutationKind, SessionMutationPort, mutate_session,
};
use zipeek_browser::time::LearningClock;
use zipeek_pedagogy::learning::LearningTime;

use super::super::PracticeSessionError;
use super::PracticeSessionStore;
use crate::practice::history::recording_preference;
use crate::practice::observations::{reconcile, reconcile_progress};

impl PracticeSessionStore {
    pub async fn update<F>(
        &self,
        id: &str,
        operation: F,
    ) -> Result<PracticeSession, PracticeSessionError>
    where
        F: FnOnce(&mut PracticeSession) -> Result<bool, PracticeSessionError> + 'static,
    {
        self.update_with(id, operation, SessionMutationKind::Save).await
    }

    pub async fn update_progress<F>(
        &self,
        id: &str,
        operation: F,
    ) -> Result<PracticeSession, PracticeSessionError>
    where
        F: FnOnce(&mut PracticeSession) -> Result<bool, PracticeSessionError> + 'static,
    {
        self.update_with(id, operation, SessionMutationKind::Progress).await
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
        self.locked(move || async move { mutate_session(&store, &id, kind, operation) })
            .await
    }

    pub(super) fn reconcile_observations(
        &self,
        session: &PracticeSession,
    ) -> Result<(), PracticeSessionError> {
        reconcile(&self.storage, session)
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
        Ok(recording_preference(&self.storage).map_err(PracticeSessionError::Storage)?
            == RecordingPreference::Enabled)
    }

    fn capture_time(&self, timestamp: i64) -> Result<LearningTime, Self::Error> {
        LearningClock::capture(timestamp)
            .map_err(|error| PracticeSessionError::Storage(error.to_string()))
    }

    fn reconcile_session(
        &self,
        session: &PracticeSession,
        scope: ObservationScope,
    ) -> Result<(), Self::Error> {
        match scope {
            ObservationScope::Completed => self.reconcile_observations(session),
            ObservationScope::Latest => reconcile_progress(&self.storage, session),
        }
    }
}
