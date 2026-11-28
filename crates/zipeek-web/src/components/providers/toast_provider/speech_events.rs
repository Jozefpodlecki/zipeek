use super::{ToastKind, ToastMessage};
use yew::prelude::*;

#[hook]
pub(super) fn use_speech_events(publish: Callback<ToastMessage>) {
    let window = crate::hooks::use_app_environment().window;
    {
        let publish = publish.clone();
        use_effect_with((), move |_| {
            let listeners = {
                let fallback = publish.clone();
                let unavailable = publish.clone();
                (
                    gloo::events::EventListener::new(
                        &window,
                        "zipeek:speech-browser-fallback",
                        move |_| {
                            fallback.emit(ToastMessage { text: "Local pronunciation unavailable. Trying browser speech instead.".to_owned(), kind: ToastKind::Success });
                        },
                    ),
                    gloo::events::EventListener::new(
                        &window,
                        "zipeek:speech-unavailable",
                        move |_| {
                            unavailable.emit(ToastMessage { text: "Mandarin audio could not play. Check your browser speech voices or audio settings.".to_owned(), kind: ToastKind::Error });
                        },
                    ),
                )
            };
            move || drop(listeners)
        });
    }
}
