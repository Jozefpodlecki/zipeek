use super::{ToastKind, ToastMessage};
use crate::{hooks::use_app_environment, services::notifications::SpeechNotification};
use yew::prelude::*;

#[hook]
pub(super) fn use_speech_events(publish: Callback<ToastMessage>) {
    let notifications = use_app_environment().notifications.speech.clone();
    use_effect_with((notifications, publish), move |(notifications, publish)| {
        let publish = publish.clone();
        let subscription = notifications.subscribe(move |notification| {
            let (text, kind) = match notification {
                SpeechNotification::BrowserFallback => (
                    "Local pronunciation unavailable. Trying browser speech instead.",
                    ToastKind::Success,
                ),
                SpeechNotification::Unavailable => (
                    "Mandarin audio could not play. Check your browser speech voices or audio settings.",
                    ToastKind::Error,
                ),
            };
            publish.emit(ToastMessage { text: text.to_owned(), kind });
        });
        move || drop(subscription)
    });
}
