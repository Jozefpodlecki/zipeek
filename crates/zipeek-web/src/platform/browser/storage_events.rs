use web_sys::{Storage, Window};
use zipeek_browser::events::StorageEvents;

use crate::word_sets::REVISION_KEY;
use zipeek_application::notifications::AppNotifications;
use zipeek_application::practice::session::SESSION_KEY_PREFIX;
use zipeek_application::preferences::KEY as PREFERENCES_KEY;

const WORD_SETS_KEY: &str = "zipeek.user_word_sets.v1";
const ACTIVE_WORD_SET_KEY: &str = "zipeek.active_dictionary_word_set.v1";

pub struct BrowserStorageEvents {
    _subscription: StorageEvents,
}

impl BrowserStorageEvents {
    pub fn new(window: &Window, local_storage: &Storage, notifications: AppNotifications) -> Self {
        Self {
            _subscription: StorageEvents::subscribe(window, local_storage, move |key| {
                publish_storage_change(&notifications, key);
            }),
        }
    }
}

fn publish_storage_change(notifications: &AppNotifications, key: Option<&str>) {
    if key.is_none() || key == Some(PREFERENCES_KEY) {
        notifications.configuration.publish();
        notifications.navigation.publish();
        notifications.recording.publish();
        notifications.word_sets.publish();
    }
    if key.is_none() || key.is_some_and(|key| key.starts_with(SESSION_KEY_PREFIX)) {
        notifications.sessions.publish();
        notifications.external_sessions.publish();
    }
    if key.is_none()
        || matches!(
            key,
            Some(WORD_SETS_KEY | ACTIVE_WORD_SET_KEY | REVISION_KEY)
        )
    {
        notifications.word_sets.publish();
    }
}
