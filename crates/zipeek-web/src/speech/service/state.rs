use std::cell::{Cell, RefCell};

use futures::channel::oneshot;

use super::SpeechError;
use crate::shared::notifications::SpeechNotification;
use crate::shared::notifications::SpeechNotifications;

#[derive(Default)]
pub struct SpeechState {
    pub(super) retry_after_ms: Cell<f64>,
    pub(super) recorded_retry_after_ms: Cell<f64>,
    request_id: Cell<u64>,
    completion: RefCell<Option<oneshot::Sender<Result<(), SpeechError>>>>,
    unavailable_notified: Cell<bool>,
}

impl SpeechState {
    pub fn next_request(&self) -> u64 {
        if let Some(sender) = self.completion.borrow_mut().take() {
            let _ = sender.send(Err(SpeechError::Cancelled));
        }
        let next = self.request_id.get().wrapping_add(1);
        self.request_id.set(next);
        next
    }

    pub fn begin_playback(
        &self,
        completion: Option<oneshot::Sender<Result<(), SpeechError>>>,
    ) -> u64 {
        let request = self.next_request();
        *self.completion.borrow_mut() = completion;
        request
    }

    pub fn complete_playback(&self, request: u64, result: Result<(), SpeechError>) {
        if self.is_current(request) && let Some(sender) = self.completion.borrow_mut().take() {
            let _ = sender.send(result);
        }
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
            SpeechNotification::Unavailable => &self.unavailable_notified,
        };
        if !flag.replace(true) {
            notifications.publish(notification);
        }
    }
}
