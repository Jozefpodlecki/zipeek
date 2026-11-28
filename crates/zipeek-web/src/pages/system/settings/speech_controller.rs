use gloo::timers::callback::Interval;
use wasm_bindgen::prelude::*;
use yew::prelude::*;

use crate::hooks::use_app_environment;
use crate::services::browser_stt;
use zipeek_browser::local_speech;

pub(super) const VOICE_SAMPLE: &str = "今天天气晴朗。";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RecordingPhase {
    Idle,
    Recording,
    Processing,
}

fn speech_error(error: JsValue, operation: &str) -> String {
    web_sys::console::error_2(&JsValue::from_str(operation), &error);
    let detail = error.as_string().unwrap_or_default().to_ascii_lowercase();
    if detail.contains("failed to fetch") || detail.contains("networkerror") {
        "Cannot reach the speech service. Check that it is running and try again.".into()
    } else if detail.contains("no transcript") || detail.contains("empty transcription") {
        "I didn’t catch that. Try again.".into()
    } else if detail.contains("permission") || detail.contains("notallowederror") {
        "Microphone permission was denied. Allow access in your browser and retry.".into()
    } else if detail.contains("500") || detail.contains("token") || detail.contains("input") {
        "Couldn’t play the sample. Try again.".into()
    } else if detail.contains("503") || detail.contains("unavailable") {
        "Local speech is unavailable. Check the service and retry.".into()
    } else {
        format!("{operation} failed. Try again.")
    }
}

pub(super) struct SpeechSettingsController {
    pub local: UseStateHandle<bool>,
    pub tts_feedback: UseStateHandle<Option<Result<String, String>>>,
    pub stt_feedback: UseStateHandle<Option<Result<String, String>>>,
    pub capabilities: UseStateHandle<Option<Result<(), String>>>,
    pub listening: UseStateHandle<bool>,
    pub recording_phase: UseStateHandle<RecordingPhase>,
    pub microphone_level: UseStateHandle<f32>,
    pub playing: UseStateHandle<bool>,
    pub on_select_browser: Callback<MouseEvent>,
    pub on_select_local: Callback<MouseEvent>,
    pub on_tts_test: Callback<MouseEvent>,
    pub on_stop_recording: Callback<MouseEvent>,
    pub on_stt_test: Callback<MouseEvent>,
    pub on_cancel: Callback<MouseEvent>,
}

#[hook]
pub(super) fn use_speech_settings_controller() -> SpeechSettingsController {
    let environment = use_app_environment();
    let local = use_state(local_speech::enabled);
    let tts_feedback = use_state(|| None::<Result<String, String>>);
    let stt_feedback = use_state(|| None::<Result<String, String>>);
    let capabilities = use_state(|| None::<Result<(), String>>);
    let listening = use_state(|| false);
    let recording_phase = use_state(|| RecordingPhase::Idle);
    let microphone_level = use_state(|| 0.0_f32);
    let playing = use_state(|| false);
    let epoch = use_mut_ref(|| 0_u64);
    {
        let microphone_level = microphone_level.clone();
        let recording_phase = recording_phase.clone();
        use_effect_with(*recording_phase, move |phase| {
            let timer = if *phase == RecordingPhase::Recording {
                Some(Interval::new(80, move || {
                    if local_speech::microphone_processing() {
                        recording_phase.set(RecordingPhase::Processing);
                    } else {
                        microphone_level.set(local_speech::microphone_level().unwrap_or(0.0));
                    }
                }))
            } else {
                None
            };
            move || drop(timer)
        });
    }

    {
        use_effect_with((), move |_| {
            move || {
                local_speech::cancel();
            }
        });
    }
    let on_select = {
        let local = local.clone();
        let tts = tts_feedback.clone();
        let stt = stt_feedback.clone();
        let capabilities = capabilities.clone();
        let epoch = epoch.clone();
        let speech = environment.speech.clone();
        let playing = playing.clone();
        let listening = listening.clone();
        let recording_phase = recording_phase.clone();
        Callback::from(move |next: bool| {
            *epoch.borrow_mut() += 1;
            let _ = speech.cancel();
            tts.set(None);
            stt.set(None);
            capabilities.set(None);
            playing.set(false);
            listening.set(false);
            recording_phase.set(RecordingPhase::Idle);
            match local_speech::select(next) {
                Ok(()) => {
                    local.set(next);
                    if next {
                        let capabilities = capabilities.clone();
                        let epoch = epoch.clone();
                        let revision = *epoch.borrow();
                        wasm_bindgen_futures::spawn_local(async move {
                            let result = local_speech::capabilities()
                                .await
                                .map(|_| ())
                                .map_err(|error| speech_error(error, "Speech connection"));
                            if *epoch.borrow() == revision {
                                capabilities.set(Some(result));
                            }
                        });
                    }
                }
                Err(error) => tts.set(Some(Err(speech_error(error, "Speech selection")))),
            }
        })
    };
    let on_select_browser = {
        let on_select = on_select.clone();
        Callback::from(move |_: MouseEvent| on_select.emit(false))
    };
    let on_select_local = {
        let on_select = on_select.clone();
        Callback::from(move |_: MouseEvent| on_select.emit(true))
    };
    let on_tts_test = {
        let feedback = tts_feedback.clone();
        let listening = listening.clone();
        let playing = playing.clone();
        let local = local.clone();
        let speech = environment.speech.clone();
        let epoch = epoch.clone();
        Callback::from(move |_: MouseEvent| {
            if *playing || *listening {
                return;
            }
            *epoch.borrow_mut() += 1;
            feedback.set(None);
            if *local {
                playing.set(true);
                let feedback = feedback.clone();
                let playing = playing.clone();
                let epoch = epoch.clone();
                let revision = *epoch.borrow();
                wasm_bindgen_futures::spawn_local(async move {
                    let result = local_speech::play(VOICE_SAMPLE)
                        .await
                        .map(|_| "".to_owned())
                        .map_err(|error| speech_error(error, "Voice test"));
                    if *epoch.borrow() == revision {
                        feedback.set(Some(result));
                        playing.set(false);
                    }
                });
            } else {
                feedback.set(Some(
                    speech
                        .speak(VOICE_SAMPLE, "zh-CN")
                        .map(|_| "".to_owned())
                        .map_err(|error| {
                            web_sys::console::error_1(&JsValue::from_str(&format!("{error:?}")));
                            "Browser voice test failed. Check your browser's speech settings."
                                .to_owned()
                        }),
                ));
            }
        })
    };
    let on_stop_recording = {
        let recording_phase = recording_phase.clone();
        let listening = listening.clone();
        let epoch = epoch.clone();
        Callback::from(move |_: MouseEvent| {
            if local_speech::finish_microphone_recording() {
                recording_phase.set(RecordingPhase::Processing);
            } else {
                *epoch.borrow_mut() += 1;
                local_speech::cancel();
                listening.set(false);
                recording_phase.set(RecordingPhase::Idle);
            }
        })
    };
    let on_stt_test = {
        let feedback = stt_feedback.clone();
        let listening = listening.clone();
        let recording_phase = recording_phase.clone();
        let microphone_level = microphone_level.clone();
        let local = local.clone();
        let playing = playing.clone();
        let window = environment.window.clone();
        let epoch = epoch.clone();
        Callback::from(move |_: MouseEvent| {
            if *listening || *playing {
                return;
            }
            *epoch.borrow_mut() += 1;
            listening.set(true);
            microphone_level.set(0.0);
            recording_phase.set(RecordingPhase::Recording);
            feedback.set(None);
            if *local {
                let feedback = feedback.clone();
                let listening = listening.clone();
                let recording_phase = recording_phase.clone();
                let epoch = epoch.clone();
                let revision = *epoch.borrow();
                wasm_bindgen_futures::spawn_local(async move {
                    let result = local_speech::transcribe_microphone()
                        .await
                        .and_then(|value| {
                            if value.trim().is_empty() {
                                Err(JsValue::from_str("no transcript"))
                            } else {
                                Ok(value)
                            }
                        })
                        .map_err(|error| speech_error(error, "Microphone test"));
                    if *epoch.borrow() == revision {
                        feedback.set(Some(result));
                        listening.set(false);
                        recording_phase.set(RecordingPhase::Idle);
                    }
                });
            } else {
                let feedback_out = feedback.clone();
                let listening_out = listening.clone();
                let recording_phase_out = recording_phase.clone();
                let epoch_out = epoch.clone();
                let revision = *epoch.borrow();
                let finished = Callback::from(move |result: Result<String, String>| {
                    if *epoch_out.borrow() != revision {
                        return;
                    }
                    feedback_out.set(Some(result));
                    listening_out.set(false);
                    recording_phase_out.set(RecordingPhase::Idle);
                });
                if let Err(error) = browser_stt::test_mandarin(&window, finished) {
                    web_sys::console::error_1(&JsValue::from_str(&error));
                    feedback.set(Some(Err(
                        "Microphone could not start. Check browser permissions.".into(),
                    )));
                    listening.set(false);
                    recording_phase.set(RecordingPhase::Idle);
                }
            }
        })
    };
    let on_cancel = {
        let playing = playing.clone();
        let listening = listening.clone();
        let recording_phase = recording_phase.clone();
        let epoch = epoch.clone();
        Callback::from(move |_: MouseEvent| {
            *epoch.borrow_mut() += 1;
            local_speech::cancel();
            playing.set(false);
            listening.set(false);
            recording_phase.set(RecordingPhase::Idle);
        })
    };
    SpeechSettingsController {
        local,
        tts_feedback,
        stt_feedback,
        capabilities,
        listening,
        recording_phase,
        microphone_level,
        playing,
        on_select_browser,
        on_select_local,
        on_tts_test,
        on_stop_recording,
        on_stt_test,
        on_cancel,
    }
}
