use std::collections::BTreeMap;
use zipeek_application::notifications::Notifications;
use zipeek_application::practice::session::{
    EvidenceSubmissionPort, PracticeSession, SessionFinalizationPort,
};
use zipeek_pedagogy::learning::LearningTime;
use zipeek_services::learning::{LearningHistoryError, LearningHistoryRepository};

use super::super::PracticeSessionError;
use super::PracticeSessionStore;

pub(super) struct SubmissionPort<'a> {
    store: &'a PracticeSessionStore,
    repository: &'a LearningHistoryRepository,
    notifications: &'a Notifications,
}

impl<'a> SubmissionPort<'a> {
    pub(super) fn new(
        store: &'a PracticeSessionStore,
        repository: &'a LearningHistoryRepository,
        notifications: &'a Notifications,
    ) -> Self {
        Self {
            store,
            repository,
            notifications,
        }
    }
}

fn storage_error(error: LearningHistoryError) -> PracticeSessionError {
    PracticeSessionError::Storage(error.to_string())
}

impl EvidenceSubmissionPort for SubmissionPort<'_> {
    type Error = PracticeSessionError;

    fn ensure_current(&self) -> Result<(), Self::Error> {
        self.store.ensure_current()
    }

    fn recording_enabled(&self) -> Result<bool, Self::Error> {
        self.store.recording_enabled()
    }

    fn capture_time(&self, timestamp: i64) -> Result<LearningTime, Self::Error> {
        self.store.capture_time(timestamp)
    }

    fn persist_record(&self, session: &PracticeSession) -> Result<(), Self::Error> {
        self.store.persist_record(session)
    }

    async fn practice_round_evidence(
        &self,
        session_id: &str,
        event_ids: Vec<String>,
    ) -> Result<BTreeMap<String, String>, Self::Error> {
        self.store.ensure_current()?;
        let result = self
            .repository
            .practice_round_evidence(session_id, event_ids)
            .await
            .map_err(storage_error)?;
        self.store.ensure_current()?;
        Ok(result)
    }

    async fn event_evidence(&self, id: &str) -> Result<Vec<String>, Self::Error> {
        self.store.ensure_current()?;
        let result = self
            .repository
            .event_evidence(id)
            .await
            .map_err(storage_error)?;
        self.store.ensure_current()?;
        Ok(result)
    }

    async fn commit(&self, id: &str, evidence: &str) -> Result<(), Self::Error> {
        self.store.ensure_current()?;
        self.repository
            .commit(id, evidence)
            .await
            .map_err(storage_error)?;
        self.store.ensure_current()?;
        Ok(())
    }

    fn notify_learning_changed(&self) {
        self.notifications.publish();
    }
}

impl SessionFinalizationPort for SubmissionPort<'_> {
    fn reconcile_observations(&self, session: &PracticeSession) -> Result<(), Self::Error> {
        self.store.reconcile_observations(session)
    }

    fn discard(&self, session: &PracticeSession) -> Result<(), Self::Error> {
        self.store.discard_locked(session)
    }

    fn remove_completed(&self, session: &PracticeSession) -> Result<(), Self::Error> {
        self.store.remove_completed_locked(session)
    }
}
