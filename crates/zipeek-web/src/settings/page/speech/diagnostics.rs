use super::feedback::*;
use super::state::SpeechTestPhase;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::local_speech;
use zipeek_services::speech::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct SpeechDiagnosticsProps {
    pub phase: SpeechTestPhase,
    pub stt_feedback: Option<Result<String, SpeechError>>,
    pub on_stop_recording: Callback<MouseEvent>,
    pub on_stt_test: Callback<MouseEvent>,
    pub on_cancel: Callback<MouseEvent>,
}

#[function_component(SpeechDiagnostics)]
pub fn speech_diagnostics(props: &SpeechDiagnosticsProps) -> Html {
    let recording = props.phase.recording_ticket().is_some();
    let busy = props.phase.recognition_active();
    let processing = matches!(
        props.phase,
        SpeechTestPhase::LocalMicrophone {
            status: MicrophoneStatus::Processing,
            ..
        }
    );
    let label = if recording {
        "Stop recording"
    } else {
        "Start speaking"
    };
    let action = if recording {
        props.on_stop_recording.clone()
    } else {
        props.on_stt_test.clone()
    };
    let icon = if recording {
        IconData::LUCIDE_SQUARE
    } else {
        IconData::LUCIDE_MIC
    };
    html! {
        <>
        <RuntimeDiagnostics />
        <div class="flex min-w-0 flex-col gap-4 rounded-xl border border-line p-4 sm:p-5">
            <h3 class={Typography::Heading.class()}>
                {"Microphone test"}
            </h3>
            <p class={Typography::BodyMuted.class()}>
                {"Speak a short Mandarin phrase."}
            </p>
            <div class="mt-auto flex min-h-11 flex-wrap items-center gap-3">
                <IconButton
                    title={label}
                    label={label}
                    on_click={action}
                    disabled={busy && !recording}
                    class="inline-flex size-10 items-center justify-center gap-2 rounded-lg bg-brand-action font-semibold text-white transition-colors hover:brightness-110 disabled:cursor-theme-wait disabled:opacity-60 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transition-none"
                    data={DataAttributes::default().with("data-speech-test-stt", "")}
                    icon={icon}
                    width="18px"
                    height="18px"
                />
                if let SpeechTestPhase::LocalMicrophone { status: MicrophoneStatus::Recording(level), .. } = props.phase {
                    if let Some(level) = level {
                        {microphone_meter(level)}
                    }
                    <span
                        class="sr-only"
                        role="status"
                    >
                        {"Microphone recording in progress"}
                    </span>
                } else if busy && !processing {
                    {speech_activity()}
                }
                if busy {
                    <Button
                        on_click={props.on_cancel.clone()}
                        class="text-sm text-muted hover:text-foreground focus-visible:outline-2 focus-visible:outline-accent"
                        data={DataAttributes::default().with("data-speech-test-cancel", "")}
                    >
                        {"Cancel"}
                    </Button>
                }
            </div>
            <div
                data-speech-stt-status=""
                class="min-h-10"
                aria-live="polite"
            >
                if processing {
                    <div
                        class="flex items-center gap-2 text-sm text-muted"
                        role="status"
                    >
                        <span
                            class="h-3 w-3 animate-spin rounded-full border-2 border-current border-r-transparent motion-reduce:animate-none"
                            aria-hidden="true"
                        />
                        {"Transcribing your speech..."}
                    </div>
                } else if let Some(result) = &props.stt_feedback {
                    {speech_feedback(result)}
                }
            </div>
        </div>
        </>
    }
}

#[function_component(RuntimeDiagnostics)]
fn runtime_diagnostics() -> Html {
    let capabilities = use_state(|| None::<Result<local_speech::LocalSpeechCapabilities, String>>);
    let refresh = {
        let capabilities = capabilities.clone();
        Callback::from(move |_: MouseEvent| {
            let capabilities = capabilities.clone();
            spawn_local(async move {
                capabilities.set(Some(
                    local_speech::service_capabilities()
                        .await
                        .map_err(|e| format!("{e:?}")),
                ));
            });
        })
    };
    {
        let capabilities = capabilities.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                capabilities.set(Some(
                    local_speech::service_capabilities()
                        .await
                        .map_err(|e| format!("{e:?}")),
                ));
            });
        });
    }
    html! {
        <div class="flex min-w-0 flex-col gap-4 rounded-xl border border-line p-4">
            <div class="flex items-center justify-between gap-3">
                <h3 class={Typography::Heading.class()}>{"Local speech runtime"}</h3>
                <IconButton
                    icon={IconData::LUCIDE_REFRESH_CW}
                    label="Refresh runtime diagnostics"
                    title="Refresh runtime diagnostics"
                    variant={ButtonVariant::CompactIconOutline}
                    on_click={refresh}
                />
            </div>
            {match &*capabilities {
                Some(Ok(value)) => html! {
                    <>
                    <div class="grid gap-3 sm:grid-cols-2">
                        {for [("Synthesis", "tts", IconData::LUCIDE_VOLUME_2), ("Recognition", "stt", IconData::LUCIDE_MIC)].into_iter().map(|(label, key, icon)| html! {
                            <div class="rounded-lg border border-line bg-raised p-4 flex flex-col gap-2">
                                <h4 class="flex items-center gap-2 font-semibold"><Icon data={icon} />{label}</h4>
                                <p class="text-sm">{value.diagnostics.get(&format!("neural_{key}_status")).map(String::as_str).unwrap_or("Not reported")}</p>
                                <p class="text-sm text-muted">{"Configured device: "}{value.diagnostics.get(&format!("{key}_device")).map(String::as_str).unwrap_or("Not reported")}</p>
                            </div>
                        })}
                    </div>
                    <p class="text-sm text-muted">{"STT defaults to CUDA; ZIPEEK_STT_DEVICE=cpu requests CPU at service startup. Voice preferences are in Playback."}</p>
                    <dl class="grid gap-3 text-sm sm:grid-cols-2">{for [
                        ("tts_checkpoint", "Configured TTS checkpoint"), ("stt_checkpoint", "Configured STT checkpoint"),
                        ("tts_pronunciation_speaker", "Default pronunciation speaker"), ("tts_expressive_speaker", "Default expressive speaker"),
                        ("tts_supported_speaker_keys", "Supported speakers"), ("neural_tts_failure", "TTS failure"), ("neural_stt_failure", "STT failure")
                    ].into_iter().map(|(key, label)| html! { <div><dt class="text-muted">{label}</dt><dd class="break-all">{value.diagnostics.get(key).map(String::as_str).unwrap_or("Not reported")}</dd></div> })}</dl>
                    </>
                },
                Some(Err(error)) => html! { <p role="alert">{error}</p> },
                None => html! { <p class="text-muted">{"Loading runtime diagnostics…"}</p> },
            }}
        </div>
    }
}
