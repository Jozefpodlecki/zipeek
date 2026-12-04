use crate::settings::use_preferences_service;
use crate::speech::{SttProvider, TtsProvider};
use yew::prelude::*;

#[function_component(SpeechProvider)]
pub fn speech_provider() -> Html {
    let preferences = use_preferences_service();
    let snapshot = use_state(|| preferences.read());
    let failure = use_state(|| None::<String>);
    let select_tts = {
        let preferences = preferences.clone();
        let snapshot = snapshot.clone();
        let failure = failure.clone();
        Callback::from(move |local: bool| {
            let provider = if local {
                TtsProvider::Local
            } else {
                TtsProvider::Browser
            };
            match preferences.update(|settings| settings.tts_provider = provider) {
                Ok(()) => {
                    snapshot.set(preferences.read());
                    failure.set(None);
                }
                Err(error) => failure.set(Some(error)),
            }
        })
    };
    let select_stt = {
        let preferences = preferences.clone();
        let snapshot = snapshot.clone();
        let failure = failure.clone();
        Callback::from(move |local: bool| {
            let provider = if local {
                SttProvider::Local
            } else {
                SttProvider::Browser
            };
            match preferences.update(|settings| settings.stt_provider = provider) {
                Ok(()) => {
                    snapshot.set(preferences.read());
                    failure.set(None);
                }
                Err(error) => failure.set(Some(error)),
            }
        })
    };
    html! {
        <div class="space-y-4">
            {for [("tts", "Pronunciation", snapshot.tts_provider == TtsProvider::Local, select_tts), ("stt", "Speech recognition", snapshot.stt_provider == SttProvider::Local, select_stt)].into_iter().map(|(kind, label, local, select)| html! {
                <fieldset class="space-y-2" aria-label={label}>
                    <legend class="font-semibold">{label}</legend>
                    <div class="grid grid-cols-2 gap-3">
                        {for [(false, "Browser"), (true, "Local")].into_iter().map(|(value, label)| {
                            let select = select.clone();
                            html! {
                                <button type="button" data-speech-preference={kind} data-speech-provider={if value {"local"} else {"browser"}} aria-pressed={(value == local).to_string()} onclick={Callback::from(move |_| select.emit(value))} class={classes!("min-h-12", "rounded-xl", "border", "p-3", "focus-visible:outline-2", "focus-visible:outline-accent", if value == local {"border-brand-action bg-accent-soft"} else {"border-line bg-surface"})}>{label}</button>
                            }
                        })}
                    </div>
                </fieldset>
            })}
            <p class="text-sm text-muted">{"Your choices are saved independently. An available provider is used automatically when the selected provider cannot perform an operation. Browser recognition may use a cloud service. Waveforms and recorded-audio transcription require local speech."}</p>
            if let Some(error) = &*failure { <p role="alert" class="text-sm">{error}</p> }
        </div>
    }
}
