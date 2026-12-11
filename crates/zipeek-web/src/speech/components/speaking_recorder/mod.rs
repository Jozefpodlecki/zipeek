use zipeek_ui::typography::Typography;
use zipeek_ui::button::{ButtonVariant, IconButton};
use zipeek_ui::attributes::DataAttributes;
use crate::platform::browser::use_browser_window;
use zipeek_application::speech::{PronunciationRequest, TargetVerification};
use crate::speech::{PreparedPronunciation, use_speech_service};

mod acoustic_view;
mod bindings;
mod checks;
mod state;

use wasm_bindgen::{JsValue, closure::Closure};

use zipeek_browser::local_speech;

use yew::prelude::*;
use yew_icons::IconData;

use self::{
    acoustic_view::AcousticView,
    bindings::RecorderBindings,
    checks::{CheckState, use_recording_checks},
    state::{RecorderAction, RecorderState, RecordingPhase},
};
use super::audio_waveform::{AudioWaveform, WaveformActivity};
use zipeek_browser::audio::WaveformPeaks;

#[derive(Properties, PartialEq)]
struct RecorderControlsProps {
    phase: RecordingPhase,
    initialized: bool,
    ready: bool,
    on_start: Callback<MouseEvent>,
    on_stop: Callback<MouseEvent>,
    on_discard: Callback<MouseEvent>,
}

#[function_component(RecorderControls)]
fn recorder_controls(props: &RecorderControlsProps) -> Html {
    let recording = props.phase == RecordingPhase::Recording;
    let busy = props.phase.is_busy();
    html! {
        <div class="flex flex-wrap gap-3">
            if recording {
                <IconButton on_click={props.on_stop.clone()} class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent" title="Stop recording" label="Stop recording" data={DataAttributes::default().with("data-action", "stop-recording")} icon={IconData::LUCIDE_SQUARE} width="20" height="20" />
            } else {
                <IconButton on_click={props.on_start.clone()} disabled={busy || !props.initialized} class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-accent" title="Record" label="Record" data={DataAttributes::default().with("data-action", "start-recording")} icon={if busy { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_MIC }} width="20" height="20" icon_class={if busy {"animate-spin motion-reduce:animate-none"} else {""}} />
            }
            if props.ready {
                <IconButton on_click={props.on_discard.clone()} class="inline-flex size-11 items-center justify-center rounded-lg border border-line focus-visible:outline-2 focus-visible:outline-accent" title="Discard recording" label="Discard recording" data={DataAttributes::default().with("data-action", "discard-recording")} icon={IconData::LUCIDE_TRASH_2} width="20" height="20" />
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct RecorderPlaybackProps {
    audio_url: String,
    on_playback_change: Callback<bool>,
}

#[function_component(RecorderPlayback)]
fn recorder_playback(props: &RecorderPlaybackProps) -> Html {
    html! {
        <audio
            data-component="speaking-playback"
            controls=true
            src={props.audio_url.clone()}
            class="w-full"
            aria-label="Play your recording"
            onplay={props.on_playback_change.reform(|_: Event| true)}
            onpause={props.on_playback_change.reform(|_: Event| false)}
            onended={props.on_playback_change.reform(|_: Event| false)}
            onerror={props.on_playback_change.reform(|_: Event| false)}
            onemptied={props.on_playback_change.reform(|_: Event| false)}
        />
    }
}

#[derive(Properties, PartialEq)]
pub struct SpeakingRecorderProps {
    /// The caller keys the recorder to the target's lifetime, so changing
    /// vocabulary or the authored sentence disposes the previous recording.
    #[prop_or_default]
    pub target: Option<PronunciationRequest>,
    #[prop_or_default]
    pub reference: Option<PreparedPronunciation>,
}

#[function_component(SpeakingRecorder)]
pub fn speaking_recorder(props: &SpeakingRecorderProps) -> Html {
    let cap_window = use_browser_window();
    let recorder = use_reducer(RecorderState::default);
    let bindings = use_mut_ref(|| None::<RecorderBindings>);
    let checks = use_recording_checks();
    let learner_playing = use_state_eq(|| false);
    let on_playback_change = {
        let learner_playing = learner_playing.clone();
        Callback::from(move |playing| learner_playing.set(playing))
    };

    {
        let recorder = recorder.clone();
        let bindings = bindings.clone();
        let window = cap_window.clone();
        use_effect_with((), move |_| {
            let levels_callback = {
                let recorder = recorder.clone();
                Closure::<dyn FnMut(JsValue)>::new(move |value: JsValue| {
                    if let Ok(levels) = serde_wasm_bindgen::from_value::<Vec<f32>>(value) {
                        recorder.dispatch(RecorderAction::LevelsChanged(levels));
                    }
                })
            };
            let status_callback = {
                let recorder = recorder.clone();
                Closure::<dyn FnMut(JsValue)>::new(move |value: JsValue| {
                    let status = value.as_string().unwrap_or_default();
                    recorder.dispatch(RecorderAction::PhaseChanged(RecordingPhase::from_bridge(
                        &status,
                    )));
                })
            };
            let finished_callback = {
                let recorder = recorder.clone();
                Closure::<dyn FnMut(JsValue)>::new(move |value: JsValue| {
                    recorder.dispatch(RecorderAction::RecordingFinished(
                        value.as_string().unwrap_or_default(),
                    ));
                })
            };
            let error_callback = {
                let recorder = recorder.clone();
                Closure::<dyn FnMut(JsValue)>::new(move |value: JsValue| {
                    let message = value
                        .as_string()
                        .filter(|text| !text.is_empty())
                        .unwrap_or_else(|| "Microphone recording failed.".to_owned());
                    recorder.dispatch(RecorderAction::Failed(message));
                })
            };

            *bindings.borrow_mut() = Some(RecorderBindings::new(
                window,
                levels_callback,
                status_callback,
                finished_callback,
                error_callback,
            ));
            recorder.dispatch(RecorderAction::Initialized);

            move || {
                local_speech::cancel();
                if let Some(active) = bindings.borrow_mut().take() {
                    active.dispose();
                }
                recorder.dispatch(RecorderAction::Disposed);
            }
        });
    }

    let on_start = {
        let recorder = recorder.clone();
        let bindings = bindings.clone();
        let checks = checks.clone();
        let learner_playing = learner_playing.clone();
        Callback::from(move |_: MouseEvent| {
            learner_playing.set(false);
            checks.reset();
            local_speech::cancel();
            recorder.dispatch(RecorderAction::StartRequested);
            if let Some(active) = bindings.borrow().as_ref() {
                active.start();
            } else {
                recorder.dispatch(RecorderAction::Failed(
                    "Microphone recorder is not initialized.".to_owned(),
                ));
            }
        })
    };
    let on_stop = {
        let bindings = bindings.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(active) = bindings.borrow().as_ref() {
                active.stop();
            }
        })
    };
    let on_discard = {
        let recorder = recorder.clone();
        let bindings = bindings.clone();
        let checks = checks.clone();
        let learner_playing = learner_playing.clone();
        Callback::from(move |_: MouseEvent| {
            learner_playing.set(false);
            checks.reset();
            local_speech::cancel();
            if let Some(active) = bindings.borrow().as_ref() {
                active.discard();
            }
            recorder.dispatch(RecorderAction::Discarded);
        })
    };
    let speech = use_speech_service();
    let on_transcribe = {
        let speech = speech.clone();
        let url = recorder.audio_url.clone();
        let checks = checks.clone();
        Callback::from(move |_: MouseEvent| checks.transcribe(speech.clone(), url.clone()))
    };
    let on_analyze = {
        let url = recorder.audio_url.clone();
        let checks = checks.clone();
        let target = props.target.clone();
        let reference = props.reference.clone();
        Callback::from(move |_: MouseEvent| checks.analyze(speech.clone(), url.clone(), target.clone(), reference.clone()))
    };
    let transcription = &*checks.transcript;
    let acoustic = &*checks.acoustic;
    let busy = checks.busy();
    let action_label = if props.target.is_some() {
        "Check spoken text"
    } else {
        "Transcribe locally"
    };
    let recording = recorder.phase == RecordingPhase::Recording;
    let ready = recorder.phase == RecordingPhase::Ready && !recorder.audio_url.is_empty();

    html! {
        <section
            data-component="speaking-recorder"
            data-recorder-phase={recorder.phase.as_data_value()}
            data-recorder-initialized={recorder.initialized.to_string()}
            data-recorder-action-count={recorder.action_count.to_string()}
            class="rounded-2xl border border-line bg-surface p-5"
            aria-label="Pronunciation Practice"
        >
            <div class="space-y-4">
                <AudioWaveform
                    peaks={WaveformPeaks::from_levels(&recorder.levels)}
                    activity={if recording { WaveformActivity::Active } else { WaveformActivity::Quiet }}
                />
                <p role="status" aria-live="polite" class={Typography::BodyMuted.class()}>
                    {recorder.phase.status()}
                </p>
                if !recorder.error.is_empty() {
                    <p role="alert" class="text-sm text-danger">
                        {&recorder.error}
                    </p>
                }
                <RecorderControls
                    phase={recorder.phase}
                    initialized={recorder.initialized}
                    ready={ready}
                    on_start={on_start}
                    on_stop={on_stop}
                    on_discard={on_discard}
                />
                if ready {
                    <RecorderPlayback audio_url={recorder.audio_url.clone()} {on_playback_change} />
                    if local_speech::allowed() {
                        <div class="flex flex-wrap gap-2">
                            <IconButton on_click={on_transcribe} disabled={busy} title={action_label} label={action_label} variant={ButtonVariant::RaisedIcon} icon={if transcription.running() { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_FILE_TEXT }} width="20" height="20" icon_class={if transcription.running() {"animate-spin motion-reduce:animate-none"} else {""}} />
                            <IconButton on_click={on_analyze} disabled={busy} title="Compare pitch" label="Compare pitch" variant={ButtonVariant::RaisedIcon} icon={if acoustic.running() { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_ACTIVITY }} width="20" height="20" icon_class={if acoustic.running() {"animate-spin motion-reduce:animate-none"} else {""}} data={DataAttributes::default().with("data-action", "analyze-pitch")} />
                        </div>
                    }
                    if transcription.running() {
                        <p role="status" class={Typography::BodyMuted.class()}>{"Recognising speech…"}</p>
                    }
                    if let CheckState::Finished(result) = transcription {
                        <p role={if result.is_ok() {"status"} else {"alert"}} class="text-sm">
                            {if result.is_ok() {"Mandarin transcript: "} else {"Transcription failed: "}}
                            if let Ok(text) = result {
                                <span lang="zh-CN">{text}</span>
                            } else if let Err(error) = result {
                                {error}
                            }
                        </p>
                        if let (Some(target), Ok(transcript)) = (&props.target, result) {
                            <TargetVerificationView target={target.clone()} transcript={transcript.clone()} />
                        }
                    }
                    if acoustic.running() {
                        <p role="status" class={Typography::BodyMuted.class()}>{"Measuring pitch…"}</p>
                    }
                    if let CheckState::Finished(result) = acoustic {
                        {match result {
                            Ok(comparison) => html! { <AcousticView comparison={comparison.clone()} suspended={busy || *learner_playing} /> },
                            Err(error) => html! { <p role="alert" class="text-sm text-danger">{error}</p> },
                        }}
                    }
                }
                <p class={Typography::Caption.class()}>
                    {"Recording stops after 30 seconds. No score is awarded."}
                    if local_speech::allowed() {
                        {" Text and pitch checks send the recording to the trusted local speech service."}
                    }
                </p>
            </div>
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct TargetVerificationProps {
    target: PronunciationRequest,
    transcript: String,
}

#[function_component(TargetVerificationView)]
fn target_verification_view(props: &TargetVerificationProps) -> Html {
    let verdict = props.target.verify_transcript(&props.transcript);
    let message = match verdict {
        TargetVerification::Match => "Recognised text matches the target.",
        TargetVerification::DifferentTranscript => "Recognised text differs from the target. Listen and try again.",
        TargetVerification::NoRecognizedText => "No spoken text was recognised. Try recording again.",
        TargetVerification::UnsupportedTarget => "Text verification is unavailable for this target.",
    };
    html! {
        <div class="space-y-1" role="status" data-component="target-verification">
            <p class={Typography::BodyMuted.class()}>{message}</p>
            <p class="text-sm">{"Expected: "}<span lang="zh-CN">{props.target.text()}</span></p>
            <p class={Typography::Caption.class()}>{"Text recognition only; pronunciation and tones are not assessed."}</p>
        </div>
    }
}
