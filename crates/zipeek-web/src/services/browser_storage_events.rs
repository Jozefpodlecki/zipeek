use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{Storage, StorageEvent, Window};

use super::{
    notifications::AppNotifications,
    practice_session_store::SESSION_KEY_PREFIX,
};
use crate::preferences::KEY as PREFERENCES_KEY;

const WORD_SETS_KEY: &str = "zipeek.user_word_sets.v1";
const ACTIVE_WORD_SET_KEY: &str = "zipeek.active_dictionary_word_set.v1";

pub(crate) struct BrowserStorageEvents {
    _listener: EventListener,
}

impl BrowserStorageEvents {
    pub(crate) fn new(
        window: &Window,
        local_storage: &Storage,
        notifications: AppNotifications,
    ) -> Self {
        let local_storage = local_storage.clone();
        let listener = EventListener::new(window, "storage", move |event| {
            let Some(event) = event.dyn_ref::<StorageEvent>() else {
                return;
            };
            if !event.storage_area().is_some_and(|area| area == local_storage) {
                return;
            }
            publish_storage_change(&notifications, event.key().as_deref());
        });
        Self { _listener: listener }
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
    }
    if key.is_none() || matches!(key, Some(WORD_SETS_KEY | ACTIVE_WORD_SET_KEY | super::word_sets_repository::REVISION_KEY)) {
        notifications.word_sets.publish();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    #[test]
    fn preferences_change_notifies_only_related_domains() {
        let notifications = AppNotifications::default();
        let navigation_calls = Rc::new(Cell::new(0));
        let session_calls = Rc::new(Cell::new(0));
        let n = navigation_calls.clone();
        let navigation = notifications.navigation.subscribe(move || n.set(n.get() + 1));
        let n = session_calls.clone();
        let sessions = notifications.sessions.subscribe(move || n.set(n.get() + 1));
        publish_storage_change(&notifications, Some(PREFERENCES_KEY));
        assert_eq!(navigation_calls.get(), 1);
        assert_eq!(session_calls.get(), 0);
        drop((navigation, sessions));
    }

    #[test]
    fn clear_notifies_all_domains() {
        let notifications = AppNotifications::default();
        let calls = Rc::new(Cell::new(0));
        let n = calls.clone();
        let subscription = notifications.sessions.subscribe(move || n.set(n.get() + 1));
        publish_storage_change(&notifications, None);
        assert_eq!(calls.get(), 1);
        drop(subscription);
    }
}
