use crate::shared::request_lifecycle::use_request_scope;
use zipeek_services::recorded_audio::RecordedAudioStatus;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::feedback::LoadingState;
use zipeek_ui::typography::Typography;

#[derive(Clone, PartialEq, Eq)]
enum AssetCheck {
    Unchecked,
    Checking,
    Complete(Result<RecordedAudioStatus, String>),
}

#[function_component(RecordedAssets)]
pub fn recorded_assets() -> Html {
    let speech = use_speech_service();
    let status = use_state(|| AssetCheck::Unchecked);
    let requests = use_request_scope();
    {
        let requests = requests.clone();
        let status = status.clone();
        use_effect_with(speech.clone(), move |_| {
            status.set(AssetCheck::Unchecked);
            move || requests.invalidate()
        });
    }
    let check = {
        let status = status.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            status.set(AssetCheck::Checking);
            let speech = speech.clone();
            let status = status.clone();
            spawn_local(async move {
                let result = speech.recorded_audio_status().await;
                if ticket.complete() {
                    status.set(AssetCheck::Complete(result));
                }
            });
        })
    };
    html! {
        <div class="space-y-2 rounded-xl border border-line p-4 text-sm">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h3 class={Typography::Heading.class()}>
                    {"Recorded audio"}
                </h3>
                <IconButton
                    on_click={check}
                    disabled={*status == AssetCheck::Checking}
                    title="Check assets"
                    label="Check assets"
                    variant={ButtonVariant::CompactIconOutline}
                    data={DataAttributes::default().with("data-recorded-audio-check", "")}
                    icon={IconData::LUCIDE_ROTATE_CCW}
                    width="18px"
                    height="18px"
                />
            </div>
            <div
                data-recorded-audio-status=""
                aria-live="polite"
                class="text-muted"
            >
                {match &*status {
                    AssetCheck::Unchecked => html! {<p>{"Not checked"}</p>},
                    AssetCheck::Checking => html! {
                        <LoadingState
                            label="Checking audio assets"
                            inline={true}
                        />
                    },
                    AssetCheck::Complete(Ok(info)) => html! {
                        <div class="space-y-1">
                            <p>
                                {format!("Available · {} word recordings · {} syllable recordings", info.words, info.syllables)}
                            </p>
                            <p>
                                {format!("{:.1} MiB · revision {}", info.byte_length as f64 / 1_048_576.0, info.revision)}
                            </p>
                        </div>
                    },
                    AssetCheck::Complete(Err(error)) => html! {
                        <p>
                            {format!("Audio assets unavailable: {error}")}
                        </p>
                    },
                }}
            </div>
            if matches!(&*status, AssetCheck::Complete(Err(_))) {
                <p class="text-muted">
                    {"Source checkout: "}
                    <code>
                        {"cargo make audio-install"}
                    </code>
                    {", then rebuild or redeploy."}
                </p>
            }
        </div>
    }
}
