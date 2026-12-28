use futures::{FutureExt, future::LocalBoxFuture};
use zipeek_application::notifications::Notifications;
use zipeek_application::practice::session::*;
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
        self.with_submission(id, database, notifications, |saved, port| {
            submit_incremental(saved, port).boxed_local()
        })
        .await
    }

    pub async fn discard_with_history(
        &self,
        expected: &PracticeSession,
        database: DatabaseService,
        notifications: &Notifications,
    ) -> Result<(), PracticeSessionError> {
        let lease = self.lease.get();
        self.with_submission(expected.id.as_str(), database, notifications, {
            let expected = expected.clone();
            move |saved, port| {
                async move { discard_with_history(saved, &expected, port).await }.boxed_local()
            }
        })
        .await?;
        self.release_lease(lease).await
    }

    pub async fn finalize_history(
        &self,
        expected: &PracticeSession,
        database: DatabaseService,
        notifications: &Notifications,
    ) -> Result<CompletionDisposition, PracticeSessionError> {
        let lease = self.lease.get();
        let result = self
            .with_submission(expected.id.as_str(), database, notifications, {
                let expected = expected.clone();
                move |saved, port| {
                    async move { finalize_history(saved, &expected, port).await }.boxed_local()
                }
            })
            .await?;
        self.release_lease(lease).await?;
        Ok(result)
    }

    async fn with_submission<T, F>(
        &self,
        id: &str,
        database: DatabaseService,
        notifications: &Notifications,
        operation: F,
    ) -> Result<T, PracticeSessionError>
    where
        T: 'static,
        F: for<'a> FnOnce(
                &'a mut PracticeSession,
                &'a SubmissionPort<'a>,
            ) -> LocalBoxFuture<'a, Result<T, PracticeSessionError>>
            + 'static,
    {
        let store = self.clone();
        let id = id.to_owned();
        let repository = LearningHistoryRepository::new(database);
        let notifications = notifications.clone();
        self.locked(move || async move {
            store.ensure_session_access(&id).await?;
            let mut saved = store.load(&id)?;
            let port = SubmissionPort::new(&store, &repository, &notifications);
            operation(&mut saved, &port).await
        })
        .await
    }
}
