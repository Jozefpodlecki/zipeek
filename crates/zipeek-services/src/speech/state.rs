use std::cell::{Cell, RefCell};
use zipeek_application::operations::RequestScope;
use zipeek_application::speech::*;

use futures::{channel::oneshot, future::AbortHandle};

use super::SpeechError;
use zipeek_application::notifications::SpeechNotification;
use zipeek_application::notifications::SpeechNotifications;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlaybackTicket(u64);

impl PlaybackTicket {
    fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

#[derive(Default)]
pub struct SpeechState {
    pub(super) optional_preparation: RequestScope,
    pub(super) download_requests: RequestScope,
    pub(super) pronunciation_retry: Cell<PronunciationRetry>,
    pub(super) source: Cell<Option<PronunciationSource>>,
    pub(super) recording_ranges: RefCell<Vec<Clip>>,
    request_id: Cell<PlaybackTicket>,
    preparation: RefCell<Option<AbortHandle>>,
    completion: RefCell<Option<oneshot::Sender<Result<(), SpeechError>>>>,
    unavailable_notified: Cell<bool>,
}

impl SpeechState {
    pub fn next_request(&self) -> PlaybackTicket {
        if let Some(preparation) = self.preparation.borrow_mut().take() {
            preparation.abort();
        }
        if let Some(sender) = self.completion.borrow_mut().take() {
            let _ = sender.send(Err(SpeechError::Cancelled));
        }
        self.source.set(None);
        self.recording_ranges.borrow_mut().clear();
        let next = self.request_id.get().next();
        self.request_id.set(next);
        next
    }

    pub fn begin_playback(
        &self,
        completion: Option<oneshot::Sender<Result<(), SpeechError>>>,
    ) -> PlaybackTicket {
        let request = self.next_request();
        *self.completion.borrow_mut() = completion;
        request
    }

    pub fn register_preparation(&self, request: PlaybackTicket, abort: AbortHandle) {
        if self.is_current(request) {
            if let Some(previous) = self.preparation.borrow_mut().replace(abort) {
                previous.abort();
            }
        } else {
            abort.abort();
        }
    }

    pub fn complete_playback(&self, request: PlaybackTicket, result: Result<(), SpeechError>) {
        if self.is_current(request) {
            self.preparation.borrow_mut().take();
            if let Some(sender) = self.completion.borrow_mut().take() {
                let _ = sender.send(result);
            }
        }
    }

    pub(super) fn current_ticket(&self) -> PlaybackTicket {
        self.request_id.get()
    }

    pub fn is_current(&self, request_id: PlaybackTicket) -> bool {
        self.request_id.get() == request_id
    }

    pub fn announce_once(
        &self,
        notifications: &SpeechNotifications,
        notification: SpeechNotification,
    ) {
        let flag = match notification {
            SpeechNotification::Unavailable => &self.unavailable_notified,
            SpeechNotification::PlaybackSourceSelected => {
                notifications.publish(notification);
                return;
            }
        };
        if !flag.replace(true) {
            notifications.publish(notification);
        }
    }
}
