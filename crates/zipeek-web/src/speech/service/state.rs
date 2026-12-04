use std::cell::Cell;

use crate::shared::notifications::SpeechNotification;
use crate::shared::notifications::SpeechNotifications;

#[derive(Default)]
pub struct SpeechState {
    pub(super) retry_after_ms: Cell<f64>,
    pub(super) recorded_retry_after_ms: Cell<f64>,
    request_id: Cell<u64>,
    fallback_notified: Cell<bool>,
    unavailable_notified: Cell<bool>,
}

impl SpeechState {
    pub fn next_request(&self) -> u64 {
        let next = self.request_id.get().wrapping_add(1);
        self.request_id.set(next);
        next
    }

    pub fn is_current(&self, request_id: u64) -> bool {
        self.request_id.get() == request_id
    }

    pub fn announce_once(
        &self,
        notifications: &SpeechNotifications,
        notification: SpeechNotification,
    ) {
        let flag = match notification {
            SpeechNotification::BrowserFallback => &self.fallback_notified,
            SpeechNotification::Unavailable => &self.unavailable_notified,
        };
        if !flag.replace(true) {
            notifications.publish(notification);
        }
    }
}
