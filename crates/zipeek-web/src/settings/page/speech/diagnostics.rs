use super::feedback::{microphone_meter, speech_activity, speech_feedback};
use super::state::SpeechTestPhase;
use zipeek_services::speech::{MicrophoneStatus, SpeechError};
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::{Button, IconButton};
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
                    <span class="sr-only" role="status">
                        {"Microphone recording in progress"}
                    </span>
                } else if busy && !processing {
                    {speech_activity()}
                }
                if busy {
                    <Button on_click={props.on_cancel.clone()} class="text-sm text-muted hover:text-foreground focus-visible:outline-2 focus-visible:outline-accent" data={DataAttributes::default().with("data-speech-test-cancel", "")}>
                        {"Cancel"}
                    </Button>
                }
            </div>
            <div data-speech-stt-status="" class="min-h-10" aria-live="polite">
                if processing {
                    <div class="flex items-center gap-2 text-sm text-muted" role="status">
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
    }
}
