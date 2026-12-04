use super::super::speech_controller::RecordingPhase;
use super::feedback::{microphone_meter, speech_activity, speech_feedback};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct SpeechDiagnosticsProps {
    pub local: bool,
    pub listening: bool,
    pub recording_phase: RecordingPhase,
    pub microphone_level: f32,
    pub stt_feedback: Option<Result<String, String>>,
    pub on_stop_recording: Callback<MouseEvent>,
    pub on_stt_test: Callback<MouseEvent>,
}

#[function_component(SpeechDiagnostics)]
pub fn speech_diagnostics(props: &SpeechDiagnosticsProps) -> Html {
    html! {
        <div class="flex min-w-0 flex-col gap-4 rounded-xl border border-line p-4 sm:p-5">
            <h3 class="font-semibold">{"Microphone test"}</h3>
            <p class="text-sm text-muted">{"Speak a short Mandarin phrase."}</p>
            <div class="mt-auto flex min-h-11 flex-wrap items-center gap-3">
                <button type="button" data-speech-test-stt="" title={if props.recording_phase == RecordingPhase::Recording {"Stop recording"} else {"Start speaking"}} aria-label={if props.recording_phase == RecordingPhase::Recording {"Stop recording"} else {"Start speaking"}} onclick={if props.local && props.recording_phase == RecordingPhase::Recording {props.on_stop_recording.clone()} else {props.on_stt_test.clone()}} disabled={props.listening && (!props.local || props.recording_phase == RecordingPhase::Processing)} class="inline-flex size-10 items-center justify-center gap-2 rounded-lg bg-brand-action font-semibold text-white transition-colors hover:brightness-110 disabled:cursor-wait disabled:opacity-60 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transition-none">
                    <Icon data={if props.recording_phase == RecordingPhase::Recording {IconData::LUCIDE_SQUARE} else {IconData::LUCIDE_MIC}} width="18px" height="18px" />

                </button>
                if props.recording_phase == RecordingPhase::Recording && props.local {
                    {microphone_meter(props.microphone_level)}
                    <span class="sr-only" role="status">{"Microphone recording in progress"}</span>
                }
                if props.listening && !props.local { {speech_activity()} }
            </div>
            <div data-speech-stt-status="" class="min-h-10" aria-live="polite">
                if props.recording_phase == RecordingPhase::Processing {
                    <div class="flex items-center gap-2 text-sm text-muted" role="status">
                        <span class="h-3 w-3 animate-spin rounded-full border-2 border-current border-r-transparent motion-reduce:animate-none" aria-hidden="true" />
                        {"Transcribing your speech..."}
                    </div>
                } else if let Some(result) = &props.stt_feedback {
                    {speech_feedback(result, true)}
                }
            </div>
        </div>
    }
}
