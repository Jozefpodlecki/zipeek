use web_sys::Storage;

use crate::platform::storage::AppStorageSession;
use crate::practice::{PracticeSessionStore, erase_observations};
use crate::shared::notifications::Notifications;

use super::{LearningHistoryError, LearningHistoryRepository};

pub async fn wipe_progress(
    repository: &LearningHistoryRepository,
    session: &AppStorageSession,
    storage: &Storage,
    sessions: &PracticeSessionStore,
    notifications: &Notifications,
) -> Result<(), LearningHistoryError> {
    let repository = repository.clone();
    let storage = storage.clone();
    let sessions = sessions.clone();
    let notifications = notifications.clone();
    session
        .with_single_window(move || async move {
            let inventory = sessions
                .recoverable_sessions()
                .map_err(LearningHistoryError::Session)?;
            if !inventory.sessions.is_empty() || inventory.invalid_records != 0 {
                return Err(LearningHistoryError::SavedSessions);
            }
            repository.erase_progress().await?;
            let observations = erase_observations(&storage);
            let courses = storage
                .remove_item("zipeek.courses.progress.v1")
                .map_err(|_| "Could not remove obsolete Courses progress".to_owned());
            notifications.publish();
            match (observations, courses) {
                (Ok(()), Ok(())) => Ok(()),
                (observations, courses) => Err(LearningHistoryError::LocalCleanup {
                    observations: observations.err().unwrap_or_default(),
                    courses: courses.err().unwrap_or_default(),
                }),
            }
        })
        .await
}
