use web_sys::Storage;

use crate::platform::storage::AppStorageSession;
use crate::practice::*;
use zipeek_application::notifications::Notifications;

use crate::platform::storage::AppStorageError;
use crate::practice::PracticeSessionError;
use thiserror::Error;
use zipeek_browser::storage::BrowserLockError;
use zipeek_services::learning::*;

#[derive(Debug, Error)]
pub enum ProgressResetError {
    #[error(transparent)]
    History(#[from] LearningHistoryError),
    #[error("Cannot inspect saved Practice sessions: {0}")]
    Session(#[source] PracticeSessionError),
    #[error("Finish or discard saved Practice sessions before wiping learning progress")]
    SavedSessions,
    #[error(transparent)]
    WindowCheck(#[from] AppStorageError),
    #[error(
        "Database progress was cleared, but local cleanup was incomplete. Retry the wipe. {observations} {courses}"
    )]
    LocalCleanup {
        observations: String,
        courses: String,
    },
}

impl From<BrowserLockError> for ProgressResetError {
    fn from(error: BrowserLockError) -> Self {
        Self::WindowCheck(AppStorageError::from(error))
    }
}

pub async fn wipe_progress(
    repository: &LearningHistoryRepository,
    native: bool,
    session: &AppStorageSession,
    storage: &Storage,
    sessions: &PracticeSessionStore,
    notifications: &Notifications,
) -> Result<(), ProgressResetError> {
    let repository = repository.clone();
    let storage = storage.clone();
    let sessions = sessions.clone();
    let notifications = notifications.clone();
    let operation = move || async move {
            let inventory = sessions
                .recoverable_sessions()
                .map_err(ProgressResetError::Session)?;
            if inventory.blocks_new_session() {
                return Err(ProgressResetError::SavedSessions);
            }
            repository.erase_progress().await?;
            let observations = erase_observations(&storage);
            let courses = storage
                .remove_item("zipeek.courses.progress.v1")
                .map_err(|_| "Could not remove obsolete Courses progress".to_owned());
            notifications.publish();
            match (observations, courses) {
                (Ok(()), Ok(())) => Ok(()),
                (observations, courses) => Err(ProgressResetError::LocalCleanup {
                    observations: observations.err().unwrap_or_default(),
                    courses: courses.err().unwrap_or_default(),
                }),
            }
        };
    if native { operation().await } else { session.with_single_window(operation).await }
}
