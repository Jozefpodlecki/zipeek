use zipeek_application::notifications::Notifications;
use zipeek_application::practice::session::{
    CompletionDisposition, PracticeSession, discard_with_history, finalize_history,
    submit_incremental,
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
            submit_incremental(
                &mut saved,
                &SubmissionPort::new(&store, &repository, &notifications),
            )
            .await
        })
        .await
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
            discard_with_history(
                &mut saved,
                &expected,
                &SubmissionPort::new(&store, &repository, &notifications),
            )
            .await
        })
        .await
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
            finalize_history(
                &mut saved,
                &expected,
                &SubmissionPort::new(&store, &repository, &notifications),
            )
            .await
        })
        .await
    }
}
