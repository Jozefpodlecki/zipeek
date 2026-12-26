use crate::settings::use_preferences_service;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_application::speech::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::layout::DisclosurePanel;
use zipeek_ui::navigation::Segment;
use zipeek_ui::typography::Typography;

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
        "min-h-10",
        "flex-row",
        "flex-wrap",
        "items-center",
        "justify-center",
        "gap-2",
        "rounded-lg",
        "border",
        "px-3",
        "py-2",
        "text-sm",
        "font-medium",
        "focus-visible:outline-2",
        "focus-visible:outline-accent",
        if selected {
            "border-accent bg-accent-soft"
        } else {
            "border-line bg-surface"
        }
    );
    html! {
        <Segment
            selected={selected}
            on_select={onclick}
            class={style}
            data={DataAttributes::default().with("data-speech-preference", kind).with("data-speech-provider", key)}
        >
            <Icon
                data={icon}
                width="18px"
                height="18px"
            />
            {label}
            if selected {
                <Icon
                    data={IconData::LUCIDE_CHECK}
                    width="14px"
                    height="14px"
                    class="text-accent"
                />
            }
        </Segment>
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
            let failure = failure.clone();
            let preferences = preferences.clone();
            let snapshot = snapshot.clone();
            spawn_local(async move {
                match preferences
                    .update(|settings| settings.tts_provider = provider)
                    .await
                {
                    Ok(()) => {
                        snapshot.set(preferences.read());
                        failure.set(None);
                    }
                    Err(error) => failure.set(Some(error)),
                }
            });
        })
    };
    let select_stt = {
        let preferences = preferences.clone();
        let snapshot = snapshot.clone();
        let failure = failure.clone();
        Callback::from(move |provider: SttProvider| {
            let failure = failure.clone();
            let preferences = preferences.clone();
            let snapshot = snapshot.clone();
            spawn_local(async move {
                match preferences
                    .update(|settings| settings.stt_provider = provider)
                    .await
                {
                    Ok(()) => {
                        snapshot.set(preferences.read());
                        failure.set(None);
                    }
                    Err(error) => failure.set(Some(error)),
                }
            });
        })
    };
    html! {
        <div class="space-y-4">
            <fieldset
                class="space-y-2"
                aria-label="Pronunciation"
            >
                <legend class="font-semibold">{"Pronunciation"}</legend>
                <div class="flex flex-wrap gap-2">
                    {for [
                        (TtsProvider::Automatic, "automatic", "Automatic", IconData::LUCIDE_WAND_2),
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
            <fieldset
                class="space-y-2"
                aria-label="Speech recognition"
            >
                <legend class="font-semibold">{"Speech recognition"}</legend>
                <div class="flex flex-wrap gap-2">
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
            if snapshot.stt_provider == SttProvider::Browser {
                <p class={Typography::Caption.class()}>{"Browser recognition may use a cloud service."}</p>
            }
            <DisclosurePanel
                class="text-xs"
                summary_class="cursor-theme-pointer text-muted hover:text-ink"
                summary={html! {{"Provider capabilities"}}}
            >
                <p class={Typography::BodyMuted.class()}>{"Automatic prefers available local synthesis, then recorded audio, then browser playback. Explicit preferences retain their priority. Recorded and local pronunciation can supply waveforms; Matching reference audio, recording references and recorded-audio transcription still require local speech."}</p>
            </DisclosurePanel>
            if let Some(error) = &*failure { <p role="alert" class="text-sm">{error}</p> }
        </div>
    }
}
