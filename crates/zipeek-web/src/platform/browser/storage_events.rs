use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{Storage, StorageEvent, Window};

use crate::practice::SESSION_KEY_PREFIX;
use crate::settings::PREFERENCES_KEY;
use crate::shared::notifications::AppNotifications;
use crate::word_sets::REVISION_KEY;

const WORD_SETS_KEY: &str = "zipeek.user_word_sets.v1";
const ACTIVE_WORD_SET_KEY: &str = "zipeek.active_dictionary_word_set.v1";

pub struct BrowserStorageEvents {
    _listener: EventListener,
}

impl BrowserStorageEvents {
    pub fn new(window: &Window, local_storage: &Storage, notifications: AppNotifications) -> Self {
        let local_storage = local_storage.clone();
        let listener = EventListener::new(window, "storage", move |event| {
            let Some(event) = event.dyn_ref::<StorageEvent>() else {
                return;
            };
            if !event
                .storage_area()
                .is_some_and(|area| area == local_storage)
            {
                return;
            }
            publish_storage_change(&notifications, event.key().as_deref());
        });
        Self {
            _listener: listener,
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
