use crate::platform::browser::use_browser_window;
use crate::speech::{SpeechOperation, use_speech_service};
use wasm_bindgen_futures::spawn_local;

mod bindings;
mod state;

use wasm_bindgen::{JsValue, closure::Closure};

use zipeek_browser::local_speech;

use yew::prelude::*;
use yew_icons::{Icon, IconData};

use self::{
    bindings::RecorderBindings,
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
                <button
                    type="button"
                    data-action="stop-recording"
                    onclick={props.on_stop.clone()}
                    class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent" title="Stop recording" aria-label="Stop recording"
                >
                    <Icon data={IconData::LUCIDE_SQUARE} width="20" height="20" />
                </button>
            } else {
                <button
                    type="button"
                    data-action="start-recording"
                    onclick={props.on_start.clone()}
                    disabled={busy || !props.initialized}
                    class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-accent" title="Record" aria-label="Record"
                >
                    <Icon data={if busy { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_MIC }} width="20" height="20" class={if busy {"animate-spin motion-reduce:animate-none"} else {""}} />
                </button>
            }
            if props.ready {
                <button
                    type="button"
                    data-action="discard-recording"
                    onclick={props.on_discard.clone()}
                    class="inline-flex size-11 items-center justify-center rounded-lg border border-line focus-visible:outline-2 focus-visible:outline-accent" title="Discard recording" aria-label="Discard recording"
                >
                    <Icon data={IconData::LUCIDE_TRASH_2} width="20" height="20" />
                </button>
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct RecorderPlaybackProps {
    audio_url: String,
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
        />
    }
}

#[derive(Clone, PartialEq)]
enum TranscriptionState {
    Idle,
    Running,
    Finished(Result<String, String>),
}

#[function_component(SpeakingRecorder)]
pub fn speaking_recorder() -> Html {
    let cap_window = use_browser_window();
    let recorder = use_reducer(RecorderState::default);
    let bindings = use_mut_ref(|| None::<RecorderBindings>);
    let transcription = use_state(|| TranscriptionState::Idle);
    let transcription_epoch = use_mut_ref(|| 0_u64);

    {
        let recorder = recorder.clone();
        let bindings = bindings.clone();
        let window = cap_window.clone();
        let transcription_epoch = transcription_epoch.clone();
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
                *transcription_epoch.borrow_mut() += 1;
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
        let transcription = transcription.clone();
        let transcription_epoch = transcription_epoch.clone();
        Callback::from(move |_: MouseEvent| {
            *transcription_epoch.borrow_mut() += 1;
            local_speech::cancel();
            transcription.set(TranscriptionState::Idle);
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
        let transcription = transcription.clone();
        let transcription_epoch = transcription_epoch.clone();
        Callback::from(move |_: MouseEvent| {
            *transcription_epoch.borrow_mut() += 1;
            local_speech::cancel();
            transcription.set(TranscriptionState::Idle);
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
        let transcription = transcription.clone();
        let transcription_epoch = transcription_epoch.clone();
        Callback::from(move |_: MouseEvent| {
            if matches!(&*transcription, TranscriptionState::Running) || url.is_empty() {
                return;
            }
            *transcription_epoch.borrow_mut() += 1;
            let revision = *transcription_epoch.borrow();
            let transcription_epoch = transcription_epoch.clone();
            let transcription = transcription.clone();
            let url = url.clone();
            transcription.set(TranscriptionState::Running);
            let speech = speech.clone();
            spawn_local(async move {
                if let Err(error) = speech.stt_provider(SpeechOperation::RecordedAudio).await {
                    if *transcription_epoch.borrow() == revision {
                        transcription.set(TranscriptionState::Finished(Err(error.to_string())));
                    }
                    return;
                }
                if *transcription_epoch.borrow() != revision {
                    return;
                }
                let result = local_speech::transcribe_recording(&url)
                    .await
                    .map(|value| JsValue::from_str(&value))
                    .and_then(|value| {
                        value
                            .as_string()
                            .ok_or_else(|| JsValue::from_str("No transcript"))
                    })
                    .map_err(|error| error.as_string().unwrap_or_else(|| format!("{error:?}")));
                if *transcription_epoch.borrow() == revision {
                    transcription.set(TranscriptionState::Finished(result));
                }
            });
        })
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
                <p role="status" aria-live="polite" class="text-sm text-muted">
                    {recorder.phase.status()}
                </p>
                if !recorder.error.is_empty() {
                    <p role="alert" class="text-sm text-red-600">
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
                    <RecorderPlayback audio_url={recorder.audio_url.clone()} />
                    if local_speech::allowed() {
                        <button type="button" onclick={on_transcribe} disabled={matches!(&*transcription, TranscriptionState::Running)}
                            title="Transcribe locally" aria-label="Transcribe locally" class="inline-flex size-11 items-center justify-center rounded-lg border border-line disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-accent">
                            <Icon data={if matches!(&*transcription, TranscriptionState::Running) { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_FILE_TEXT }} width="20" height="20" class={if matches!(&*transcription, TranscriptionState::Running) {"animate-spin motion-reduce:animate-none"} else {""}} />
                        </button>
                    }
                    if let TranscriptionState::Finished(result) = &*transcription {
                        <p role={if result.is_ok() {"status"} else {"alert"}} class="text-sm">
                            {if result.is_ok() {"Mandarin transcript: "} else {"Transcription failed: "}}
                            <span lang="zh-CN">{result.as_ref().map(String::as_str).unwrap_or_else(|error| error.as_str())}</span>
                        </p>
                    }
                }
                <p class="text-xs text-muted">
                    {"Recordings stay in this browser tab. Local transcription is optional and sends the selected recording only to the loopback Whisper service. No score is awarded. Recording stops automatically after 30 seconds."}
                </p>
            </div>
        </section>
    }
}
