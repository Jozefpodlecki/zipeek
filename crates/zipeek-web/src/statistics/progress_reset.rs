use js_sys::Array;
use web_sys::{Storage, Window};

use crate::courses::CourseProgressStore;
use crate::platform::browser::{await_js, js_call, js_property};
use crate::practice::{PracticeSessionStore, erase_observations};
use crate::shared::notifications::Notifications;

use super::{LearningHistoryError, LearningHistoryRepository};

pub async fn wipe_progress(
    repository: &LearningHistoryRepository,
    window: &Window,
    storage: &Storage,
    sessions: &PracticeSessionStore,
    notifications: &Notifications,
) -> Result<(), LearningHistoryError> {
    let inventory = sessions
        .recoverable_sessions()
        .map_err(LearningHistoryError::Session)?;
    if !inventory.sessions.is_empty() || inventory.invalid_records != 0 {
        return Err(LearningHistoryError::SavedSessions);
    }
    ensure_no_other_app_window(window)
        .await
        .map_err(LearningHistoryError::WindowCheck)?;
    repository.erase_progress().await?;
    let observations = erase_observations(storage);
    let courses = CourseProgressStore::new(storage.clone()).clear();
    notifications.publish();
    match (observations, courses) {
        (Ok(()), Ok(())) => Ok(()),
        (observations, courses) => Err(LearningHistoryError::LocalCleanup {
            observations: observations.err().unwrap_or_default(),
            courses: courses.err().unwrap_or_default(),
        }),
    }
}

async fn ensure_no_other_app_window(window: &Window) -> Result<(), String> {
    let locks = js_property(window.navigator().as_ref(), "locks")?;
    if !locks.is_object() {
        return Err("This browser cannot check for other Zipeek windows".into());
    }
    let snapshot = await_js(js_call(&locks, "query", &[])?).await?;
    let held = Array::from(&js_property(&snapshot, "held")?);
    let app_sessions = held
        .iter()
        .filter(|lock| {
            js_property(lock, "name")
                .ok()
                .and_then(|name| name.as_string())
                .as_deref()
                == Some("zipeek-app-storage-session")
        })
        .count();
    if app_sessions != 1 {
        return Err("Close other Zipeek tabs or windows before wiping learning progress".into());
    }
    Ok(())
}
