use crate::platform::browser::use_browser_window;
use zipeek_services::speech::PreparedPronunciation;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use zipeek_application::speech::{PronunciationRequest, TargetVerification};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::{ButtonVariant, IconButton};
use zipeek_plugin_web::practice::feedback::{ContinueExercise, ContinueExerciseKind};
use zipeek_ui::typography::Typography;

mod acoustic_view;
mod bindings;
mod checks;
mod results;
mod state;

use wasm_bindgen::{JsValue, closure::Closure};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::HtmlMediaElement;

use zipeek_browser::local_speech;

use yew::prelude::*;
use yew_icons::{Icon, IconData};

use self::{bindings::RecorderBindings, checks::{CheckState, use_recording_checks}, results::RecordingResults, state::*};
use zipeek_plugin_web::speech::*;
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
                <IconButton
                    on_click={props.on_stop.clone()}
                    class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent"
                    title="Stop recording"
                    label="Stop recording"
                    data={DataAttributes::default().with("data-action", "stop-recording")}
                    icon={IconData::LUCIDE_SQUARE}
                    width="20"
                    height="20"
                />
            } else {
                <IconButton
                    on_click={props.on_start.clone()}
                    disabled={busy || !props.initialized}
                    class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-accent"
                    title="Record"
                    label="Record"
                    data={DataAttributes::default().with("data-action", "start-recording")}
                    icon={if busy { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_MIC }}
                    width="20"
                    height="20"
                    icon_class={if busy {"animate-spin motion-reduce:animate-none"} else {""}}
                />
            }
            if props.ready {
                <IconButton
                    on_click={props.on_discard.clone()}
                    class="inline-flex size-11 items-center justify-center rounded-lg border border-line focus-visible:outline-2 focus-visible:outline-accent"
                    title="Discard recording"
                    label="Discard recording"
                    data={DataAttributes::default().with("data-action", "discard-recording")}
                    icon={IconData::LUCIDE_TRASH_2}
                    width="20"
                    height="20"
                />
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct RecorderPlaybackProps {
    audio_url: String,
    on_playback_change: Callback<bool>,
    #[prop_or_default]
    compact: bool,
    #[prop_or_default]
    disabled: bool,
}

#[function_component(RecorderPlayback)]
fn recorder_playback(props: &RecorderPlaybackProps) -> Html {
    let audio = use_node_ref();
    {
        let audio = audio.clone();
        use_effect_with((), move |_| {
            let element = audio.cast::<HtmlMediaElement>();
            move || {
                if let Some(element) = element {
                    let _ = element.pause();
                    element.set_src("");
                }
            }
        });
    }
    let playing = use_state_eq(|| false);
    let failed = use_state_eq(|| false);
    let on_change = {
        let playing = playing.clone();
        let on_playback_change = props.on_playback_change.clone();
        Callback::from(move |active| {
            playing.set(active);
            on_playback_change.emit(active);
        })
    };
    let toggle = {
        let audio = audio.clone();
        let on_change = on_change.clone();
        let failed = failed.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(element) = audio.cast::<HtmlMediaElement>() else { return; };
            if !element.paused() {
                let _ = element.pause();
                return;
            }
            failed.set(false);
            match element.play() {
                Ok(promise) => {
                    let failed = failed.clone();
                    let on_change = on_change.clone();
                    // Register pending playback immediately so auto-continuation is suspended.
                    on_change.emit(true);
                    spawn_local(async move {
                        if JsFuture::from(promise).await.is_err() {
                            failed.set(true);
                            on_change.emit(false);
                        }
                    });
                }
                Err(_) => { failed.set(true); on_change.emit(false); }
            }
        })
    };
    let on_error = {
        let failed = failed.clone();
        let on_change = on_change.clone();
        Callback::from(move |_: Event| {
            failed.set(true);
            on_change.emit(false);
        })
    };
    html! {
        <>
            <audio
                ref={audio}
                data-component="speaking-playback"
                controls={!props.compact}
                src={props.audio_url.clone()}
                class={if props.compact { "hidden" } else { "w-full" }}
                aria-label="Play your recording"
                onplay={on_change.reform(|_: Event| true)}
                onpause={on_change.reform(|_: Event| false)}
                onended={on_change.reform(|_: Event| false)}
                onerror={on_error}
                onemptied={on_change.reform(|_: Event| false)}
            />
            if props.compact {
                <IconButton
                    variant={ButtonVariant::RaisedIcon}
                    icon={if *playing { IconData::LUCIDE_SQUARE } else { IconData::LUCIDE_PLAY }}
                    title={if *failed { "Playback failed. Try again" } else if *playing { "Stop recording playback" } else { "Play your recording" }}
                    label={if *playing { "Stop recording playback" } else { "Play your recording" }}
                    on_click={toggle}
                    disabled={props.disabled}
                    data={DataAttributes::default().with("data-action", "play-recording")}
                    width="20"
                    height="20"
                />
                if *failed {
                    <span
                        role="alert"
                        class="sr-only"
                    >{"Recording playback failed."}</span>
                }
            }
        </>
    }
}

#[derive(Properties, PartialEq)]
pub struct SpeakingRecorderProps {
    #[prop_or_default]
    pub target: Option<PronunciationRequest>,
    #[prop_or_default]
    pub reference: Option<PreparedPronunciation>,
    /// A supplied continuation selects the compact Practice interaction.
    #[prop_or_default]
    pub on_continue: Option<Callback<()>>,
    #[prop_or_default]
    pub on_match: Callback<bool>,
}

#[function_component(SpeakingRecorder)]
pub fn speaking_recorder(props: &SpeakingRecorderProps) -> Html {
    let cap_window = use_browser_window();
    let recorder = use_reducer(RecorderState::default);
    let bindings = use_mut_ref(|| None::<RecorderBindings>);
    let checks = use_recording_checks();
    let learner_playing = use_state_eq(|| false);
    let reference_playing = use_state_eq(|| false);
    let practice = props.on_continue.is_some();
    let speech = use_speech_service();
    let on_reference_change = {
        let reference_playing = reference_playing.clone();
        let on_match = props.on_match.clone();
        Callback::from(move |playing| {
            if playing { on_match.emit(false); }
            reference_playing.set(playing);
        })
    };
    let on_playback_change = {
        let learner_playing = learner_playing.clone();
        let on_match = props.on_match.clone();
        Callback::from(move |playing| {
            if playing { on_match.emit(false); }
            learner_playing.set(playing);
        })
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
        let speech = speech.clone();
        let on_match = props.on_match.clone();
        Callback::from(move |_: MouseEvent| {
            learner_playing.set(false);
            on_match.emit(false);
            checks.reset();
            let _ = speech.cancel();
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
        let on_match = props.on_match.clone();
        Callback::from(move |_: MouseEvent| {
            learner_playing.set(false);
            on_match.emit(false);
            checks.reset();
            local_speech::cancel();
            if let Some(active) = bindings.borrow().as_ref() {
                active.discard();
            }
            recorder.dispatch(RecorderAction::Discarded);
        })
    };
    let on_transcribe = {
        let speech = speech.clone();
        let url = recorder.audio_url.clone();
        let checks = checks.clone();
        Callback::from(move |_: MouseEvent| checks.transcribe(speech.clone(), url.clone()))
    };
    let on_analyze = {
        let speech = speech.clone();
        let url = recorder.audio_url.clone();
        let checks = checks.clone();
        let target = props.target.clone();
        let reference = props.reference.clone();
        Callback::from(move |_: MouseEvent| {
            checks.analyze(
                speech.clone(),
                url.clone(),
                target.clone(),
                reference.clone(),
            )
        })
    };
    let busy = checks.busy();
    let recording = recorder.phase == RecordingPhase::Recording;
    let ready = recorder.phase == RecordingPhase::Ready && !recorder.audio_url.is_empty();

    // Key by completed recording, not waveform updates or transcript state.
    // Each new URL is checked once, with explicit retry available on failure.
    {
        let speech = speech.clone();
        let checks = checks.clone();
        use_effect_with((practice, ready, recorder.audio_url.clone()), move |(practice, ready, url)| {
            if *practice && *ready {
                checks.transcribe(speech, url.clone());
            }
        });
    }
    let verdict = match (&*checks.transcript, &props.target) {
        (CheckState::Finished(Ok(text)), Some(target)) => Some(target.verify_transcript(text)),
        _ => None,
    };
    let matched = practice && ready && !busy && !*learner_playing && !*reference_playing
        && verdict == Some(TargetVerification::Match);
    {
        let on_match = props.on_match.clone();
        use_effect_with(matched, move |matched| on_match.emit(*matched));
    }
    if let Some(on_continue) = &props.on_continue {
        let locked = recorder.phase.is_busy() || recording || busy;
        let can_continue = ready && matches!(&*checks.transcript, CheckState::Finished(_))
            && !locked && !*learner_playing && !*reference_playing;
        let on_continue = on_continue.clone().reform(|_: MouseEvent| ());
        let is_checking = checks.transcript.running();
        let feedback = match &*checks.transcript {
            CheckState::Finished(Ok(text)) => match verdict {
                Some(TargetVerification::Match) => html! {
                    <span
                        class="inline-flex items-center gap-2 text-accent"
                        title="Recognized text matches; pronunciation and tones are not scored"
                    >
                        <Icon
                            data={IconData::LUCIDE_CHECK}
                            width="18"
                            height="18"
                        />
                        <span>{"Text matched"}</span>
                    </span>
                },
                Some(TargetVerification::DifferentTranscript) => html! {
                    <span class="text-muted">{"Heard: "}<span lang="zh-Hans" class="text-ink">{text}</span></span>
                },
                Some(TargetVerification::NoRecognizedText) => html! { <span class="text-muted">{"No speech recognized"}</span> },
                _ => html! { <span class="text-muted">{"Text check unavailable"}</span> },
            },
            CheckState::Finished(Err(error)) => html! {
                <span
                    role="alert"
                    class="text-muted"
                    title={error.clone()}
                >{"Speech recognition unavailable"}</span>
            },
            _ => Html::default(),
        };
        return html! {
            <section
                data-component="speaking-recorder"
                data-recorder-phase={recorder.phase.as_data_value()}
                data-recorder-initialized={recorder.initialized.to_string()}
                data-recorder-action-count={recorder.action_count.to_string()}
                class="space-y-4"
                aria-label="Pronunciation recording"
            >
                <AudioWaveform
                    peaks={WaveformPeaks::from_levels(&recorder.levels)}
                    activity={if recording { WaveformActivity::Active } else { WaveformActivity::Quiet }}
                />
                <span
                    class="sr-only"
                    role="status"
                    aria-live="polite"
                >{recorder.phase.status()}</span>
                if !recorder.error.is_empty() {
                    <p
                        role="alert"
                        class="text-sm text-danger"
                    >{&recorder.error}</p>
                }
                <div
                    class="flex items-center justify-center gap-2 text-sm"
                    role="status"
                    aria-live="polite"
                    data-component="target-verification"
                >
                    if is_checking {
                        <span
                            class="loading-spinner"
                            aria-hidden="true"
                        />
                        <span class="sr-only">{"Checking spoken text"}</span>
                    } else {
                        {feedback}
                        if matches!(&*checks.transcript, CheckState::Finished(Err(_))) {
                            <IconButton
                                variant={ButtonVariant::CompactIconOutline}
                                icon={IconData::LUCIDE_REFRESH_CW}
                                title="Retry speech recognition"
                                label="Retry speech recognition"
                                on_click={on_transcribe.clone()}
                                disabled={locked}
                                width="18"
                                height="18"
                            />
                        }
                    }
                </div>
                <div class="flex flex-wrap items-center justify-center gap-3">
                    if let Some(reference) = &props.reference {
                        <PreparedAudioPlayer
                            pronunciation={reference.clone()}
                            autoplay={false}
                            layout={PreparedAudioLayout::Compact}
                            suspended={locked || *learner_playing}
                            on_playback_change={on_reference_change}
                        />
                    }
                    <IconButton
                        on_click={if recording { on_stop.clone() } else { on_start.clone() }}
                        disabled={!recording && (locked || !recorder.initialized || *learner_playing || *reference_playing)}
                        title={if recording { "Stop recording" } else { "Record" }}
                        label={if recording { "Stop recording" } else { "Record" }}
                        data={DataAttributes::default().with("data-action", if recording { "stop-recording" } else { "start-recording" })}
                        icon={if recording { IconData::LUCIDE_SQUARE } else { IconData::LUCIDE_MIC }}
                        class="grid size-14 shrink-0 place-items-center rounded-full bg-brand-action text-white hover:bg-brand-hover disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent"
                        width="24"
                        height="24"
                    />
                    if ready {
                        <RecorderPlayback key={recorder.audio_url.clone()} audio_url={recorder.audio_url.clone()}
                            {on_playback_change} compact=true disabled={locked || *reference_playing} />
                        <IconButton
                            variant={ButtonVariant::RaisedIcon}
                            icon={IconData::LUCIDE_TRASH_2}
                            title="Discard recording"
                            label="Discard recording"
                            data={DataAttributes::default().with("data-action", "discard-recording")}
                            on_click={on_discard}
                            disabled={recorder.phase.is_busy() || recording || *learner_playing || *reference_playing}
                            width="20"
                            height="20"
                        />
                    }
                    <ContinueExercise
                        {on_continue}
                        disabled={!can_continue}
                        kind={ContinueExerciseKind::Speaking}
                    />
                </div>
            </section>
        };
    }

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
                <p
                    role="status"
                    aria-live="polite"
                    class={Typography::BodyMuted.class()}
                >
                    {recorder.phase.status()}
                </p>
                if !recorder.error.is_empty() {
                    <p
                        role="alert"
                        class="text-sm text-danger"
                    >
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
                    <RecorderPlayback
                        audio_url={recorder.audio_url.clone()}
                        {on_playback_change}
                    />
                    <RecordingResults
                        allowed={local_speech::allowed()}
                        {busy}
                        suspended={busy || *learner_playing}
                        target={props.target.clone()}
                        transcription={(*checks.transcript).clone()}
                        acoustic={(*checks.acoustic).clone()}
                        {on_transcribe}
                        {on_analyze}
                    />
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
