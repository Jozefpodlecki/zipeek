use zipeek_application::notifications::Notifications;
use zipeek_application::practice::session::{
    CompletionDisposition, PracticeSession, SessionStateError,
    completed_removal_allowed, submit_completed, submit_incremental,
};
use zipeek_services::database::DatabaseService;
use zipeek_services::learning::LearningHistoryRepository;

use super::super::PracticeSessionError;
use super::{PracticeSessionStore, submission::SubmissionPort};

impl PracticeSessionStore {
    pub async fn flush_history(
        &self,
        id: &str,
        database: DatabaseService,
        notifications: &Notifications,
    ) -> Result<CompletionDisposition, PracticeSessionError> {
        let store = self.clone();
        let id = id.to_owned();
        let repository = LearningHistoryRepository::new(database);
        let notifications = notifications.clone();
        self.locked(move || async move {
            let mut saved = store.load(&id)?;
            submit_incremental(&mut saved, &SubmissionPort::new(&store, &repository, &notifications)).await
        }).await
    }

    pub async fn discard_with_history(
        &self,
        expected: &PracticeSession,
        database: DatabaseService,
        notifications: &Notifications,
    ) -> Result<(), PracticeSessionError> {
        let store = self.clone();
        let expected = expected.clone();
        let repository = LearningHistoryRepository::new(database);
        let notifications = notifications.clone();
        self.locked(move || async move {
            let mut saved = store.load(expected.id.as_str())?;
            if !saved.same_progress_as(&expected) {
                return Err(PracticeSessionError::State(SessionStateError::OutOfDate));
            }
            if saved.is_completed() {
                store.reconcile_observations(&saved)?;
                submit_completed(&mut saved, &SubmissionPort::new(&store, &repository, &notifications)).await?;
            } else {
                submit_incremental(&mut saved, &SubmissionPort::new(&store, &repository, &notifications)).await?;
            }
            store.ensure_current()?;
            store.discard_locked(&saved)
        }).await
    }

    pub async fn finalize_history(
        &self,
        expected: &PracticeSession,
        database: DatabaseService,
        notifications: &Notifications,
    ) -> Result<CompletionDisposition, PracticeSessionError> {
        let store = self.clone();
        let expected = expected.clone();
        let repository = LearningHistoryRepository::new(database);
        let notifications = notifications.clone();
        self.locked(move || async move {
            let mut saved = store.load(expected.id.as_str())?;
            completed_removal_allowed(&saved, &expected)?;
            store.reconcile_observations(&saved)?;
            let disposition = submit_completed(&mut saved, &SubmissionPort::new(&store, &repository, &notifications)).await?;
            store.ensure_current()?;
            store.remove_completed_locked(&saved)?;
            Ok(disposition)
        }).await
    }

}
