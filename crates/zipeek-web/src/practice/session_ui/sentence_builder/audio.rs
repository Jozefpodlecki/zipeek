use zipeek_services::speech::{PlaybackTicket, SpeechError};
use zipeek_plugin_web::contexts::speech::use_speech_service;
use wasm_bindgen_futures::spawn_local;
use yew::{Callback, hook};
use yew::functional::{use_effect_with, use_mut_ref};

#[hook]
pub fn use_builder_audio() -> Callback<String> {
    let speech = use_speech_service();
    let active = use_mut_ref(|| None::<PlaybackTicket>);
    {
        let active = active.clone();
        use_effect_with(speech.clone(), move |speech| {
            let speech = speech.clone();
            move || {
                if let Some(ticket) = active.borrow_mut().take() {
                    speech.cancel_pronunciation(ticket);
                }
            }
        });
    }
    Callback::from(move |text: String| {
        if let Some(ticket) = active.borrow_mut().take() {
            speech.cancel_pronunciation(ticket);
        }
        match speech.inspect_pronunciation(&text, None) {
            Ok(playback) => {
                let ticket = playback.ticket;
                *active.borrow_mut() = Some(ticket);
                let active = active.clone();
                spawn_local(async move {
                    let result = playback.completed().await;
                    if *active.borrow() != Some(ticket) {
                        return;
                    }
                    active.borrow_mut().take();
                    if let Err(error) = result && !matches!(error, SpeechError::Cancelled) {
                        log::warn!("Sentence Builder playback failed: {error}");
                    }
                });
            }
            Err(error) => log::warn!("Sentence Builder pronunciation failed: {error}"),
        }
    })
}
