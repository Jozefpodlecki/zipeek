use std::{cell::Cell, rc::Rc};

use crate::settings::use_preferences_service;
use crate::speech::{RecordedAudioStatus, SttProvider, TtsProvider, use_speech_service};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

fn provider_card(
    kind: &'static str,
    key: &'static str,
    label: &'static str,
    icon: IconData,
    selected: bool,
    onclick: Callback<MouseEvent>,
) -> Html {
    let style = classes!(
        "flex",
        "min-h-24",
        "flex-col",
        "items-center",
        "justify-center",
        "gap-2",
        "rounded-xl",
        "border",
        "p-3",
        "text-sm",
        "font-medium",
        "focus-visible:outline-2",
        "focus-visible:outline-accent",
        if selected {
            "border-brand-action bg-accent-soft"
        } else {
            "border-line bg-surface"
        }
    );
    html! {
        <button type="button" data-speech-preference={kind} data-speech-provider={key}
            aria-pressed={selected.to_string()} {onclick} class={style}>
            <Icon data={icon} width="28px" height="28px" />
            {label}
        </button>
    }
}

#[derive(Clone, PartialEq, Eq)]
enum AssetCheck {
    Unchecked,
    Checking,
    Complete(Result<RecordedAudioStatus, String>),
}

#[function_component(RecordedAssets)]
fn recorded_assets() -> Html {
    let speech = use_speech_service();
    let status = use_state(|| AssetCheck::Unchecked);
    let live = use_mut_ref(|| Rc::new(Cell::new(true)));
    let pending = use_mut_ref(|| Rc::new(Cell::new(false)));
    {
        let live = live.borrow().clone();
        use_effect_with((), move |_| move || live.set(false));
    }
    let check = {
        let status = status.clone();
        let live = live.borrow().clone();
        let pending = pending.borrow().clone();
        Callback::from(move |_: MouseEvent| {
            if pending.replace(true) {
                return;
            }
            status.set(AssetCheck::Checking);
            let speech = speech.clone();
            let status = status.clone();
            let live = live.clone();
            let pending = pending.clone();
            spawn_local(async move {
                let result = speech.recorded_audio_status().await;
                pending.set(false);
                if live.get() {
                    status.set(AssetCheck::Complete(result));
                }
            });
        })
    };
    html! {
        <div class="space-y-2 rounded-xl border border-line p-4 text-sm">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h3 class="font-semibold">{"Recorded audio assets"}</h3>
                <button type="button" data-recorded-audio-check="" onclick={check}
                    disabled={*status == AssetCheck::Checking}
                    class="rounded-lg border border-line px-3 py-2 disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-accent">
                    {"Check assets"}
                </button>
            </div>
            <div data-recorded-audio-status="" aria-live="polite" class="text-muted">
                {match &*status {
                    AssetCheck::Unchecked => html! {<p>{"Not checked. Checking downloads and validates the shared audio archive."}</p>},
                    AssetCheck::Checking => html! {<p>{"Checking audio index and archive…"}</p>},
                    AssetCheck::Complete(Ok(info)) => html! {
                        <div class="space-y-1">
                            <p>{format!("Available · {} word recordings · {} syllable recordings", info.words, info.syllables)}</p>
                            <p>{format!("{:.1} MiB · revision {}", info.byte_length as f64 / 1_048_576.0, info.revision)}</p>
                        </div>
                    },
                    AssetCheck::Complete(Err(error)) => html! {<p>{format!("Audio assets unavailable: {error}")}</p>},
                }}
            </div>
            <p class="text-muted">{"Install optional assets in the source checkout with "}<code>{"cargo make audio-install"}</code>{" and rebuild or redeploy."}</p>
        </div>
    }
}

#[function_component(SpeechProvider)]
pub fn speech_provider() -> Html {
    let preferences = use_preferences_service();
    let snapshot = use_state(|| preferences.read());
    let failure = use_state(|| None::<String>);
    let select_tts = {
        let preferences = preferences.clone();
        let snapshot = snapshot.clone();
        let failure = failure.clone();
        Callback::from(move |provider: TtsProvider| {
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
        Callback::from(move |provider: SttProvider| {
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
            <fieldset class="space-y-2" aria-label="Pronunciation">
                <legend class="font-semibold">{"Pronunciation"}</legend>
                <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
                    {for [
                        (TtsProvider::Browser, "browser", "Browser synthesis", IconData::LUCIDE_GLOBE),
                        (TtsProvider::Local, "local", "Local speech engine", IconData::LUCIDE_CPU),
                        (TtsProvider::Recorded, "recorded", "Recorded Mandarin audio", IconData::LUCIDE_FILE_AUDIO),
                    ].into_iter().map(|(value, key, label, icon)| {
                        let select = select_tts.clone();
                        provider_card("tts", key, label, icon, snapshot.tts_provider == value,
                            Callback::from(move |_| select.emit(value)))
                    })}
                </div>
            </fieldset>
            if snapshot.tts_provider == TtsProvider::Recorded { <RecordedAssets /> }
            <fieldset class="space-y-2" aria-label="Speech recognition">
                <legend class="font-semibold">{"Speech recognition"}</legend>
                <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
                    {for [
                        (SttProvider::Browser, "browser", "Browser speech recognition", IconData::LUCIDE_GLOBE),
                        (SttProvider::Local, "local", "Local transcription engine", IconData::LUCIDE_CPU),
                    ].into_iter().map(|(value, key, label, icon)| {
                        let select = select_stt.clone();
                        provider_card("stt", key, label, icon, snapshot.stt_provider == value,
                            Callback::from(move |_| select.emit(value)))
                    })}
                </div>
            </fieldset>
            <p class="text-sm text-muted">{"Your choices are saved independently. Available alternatives are used automatically. Browser recognition may use a cloud service. Recorded and local pronunciation can supply waveforms; Matching reference audio, recording references and recorded-audio transcription still require local speech."}</p>
            if let Some(error) = &*failure { <p role="alert" class="text-sm">{error}</p> }
        </div>
    }
}
