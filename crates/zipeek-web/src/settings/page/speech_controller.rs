use crate::speech::{SpeechOperation, SpeechProvider, use_speech_service};
use wasm_bindgen_futures::spawn_local;
use web_sys::console::error_1;

use gloo::timers::callback::Interval;
use wasm_bindgen::prelude::*;
use yew::prelude::*;

use zipeek_browser::local_speech;

pub const VOICE_SAMPLE: &str = "今天天气晴朗。";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RecordingPhase {
    Idle,
    Recording,
    Processing,
}

pub struct SpeechSettingsController {
    pub local: UseStateHandle<bool>,
    pub tts_feedback: UseStateHandle<Option<Result<String, String>>>,
    pub stt_feedback: UseStateHandle<Option<Result<String, String>>>,
    pub listening: UseStateHandle<bool>,
    pub recording_phase: UseStateHandle<RecordingPhase>,
    pub microphone_level: UseStateHandle<f32>,
    pub playing: UseStateHandle<bool>,
    pub on_tts_test: Callback<MouseEvent>,
    pub on_stop_recording: Callback<MouseEvent>,
    pub on_stt_test: Callback<MouseEvent>,
    pub on_cancel: Callback<MouseEvent>,
}

#[hook]
pub fn use_speech_settings_controller() -> SpeechSettingsController {
    let cap_speech = use_speech_service();
    let local = use_state(|| false);
    let tts_feedback = use_state(|| None::<Result<String, String>>);
    let stt_feedback = use_state(|| None::<Result<String, String>>);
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
        let speech = cap_speech.clone();
        let epoch = epoch.clone();
        use_effect_with((), move |_| {
            move || {
                *epoch.borrow_mut() += 1;
                if let Err(error) = speech.cancel() {
                    log::warn!("Speech cancellation failed: {error}");
                }
            }
        });
    }
    let on_tts_test = {
        let feedback = tts_feedback.clone();
        let listening = listening.clone();
        let playing = playing.clone();
        let speech = cap_speech.clone();
        let epoch = epoch.clone();
        Callback::from(move |_: MouseEvent| {
            if *playing || *listening {
                return;
            }
            *epoch.borrow_mut() += 1;
            feedback.set(None);
            feedback.set(Some(
                speech
                    .speak_mandarin(VOICE_SAMPLE)
                    .map(|_| "".to_owned())
                    .map_err(|error| {
                        error_1(&JsValue::from_str(&format!("{error:?}")));
                        "Mandarin speech playback is unavailable. Check the speech service and browser settings."
                            .to_owned()
                    }),
            ));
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
        let speech = cap_speech.clone();
        let feedback = stt_feedback.clone();
        let listening = listening.clone();
        let recording_phase = recording_phase.clone();
        let local = local.clone();
        let epoch = epoch.clone();
        Callback::from(move |_: MouseEvent| {
            if *listening {
                return;
            }
            *epoch.borrow_mut() += 1;
            let revision = *epoch.borrow();
            listening.set(true);
            feedback.set(None);
            let speech = speech.clone();
            let feedback = feedback.clone();
            let listening = listening.clone();
            let recording_phase = recording_phase.clone();
            let local = local.clone();
            let epoch = epoch.clone();
            spawn_local(async move {
                let result = match speech.stt_provider(SpeechOperation::Microphone).await {
                    Ok(provider) if *epoch.borrow() == revision => {
                        local.set(provider == SpeechProvider::Local);
                        recording_phase.set(RecordingPhase::Recording);
                        speech
                            .recognize_microphone(provider)
                            .await
                            .map_err(|error| error.to_string())
                    }
                    Ok(_) => return,
                    Err(error) => Err(error.to_string()),
                };
                if *epoch.borrow() == revision {
                    feedback.set(Some(result));
                    listening.set(false);
                    recording_phase.set(RecordingPhase::Idle);
                }
            });
        })
    };
    let on_cancel = {
        let speech = cap_speech.clone();
        let playing = playing.clone();
        let listening = listening.clone();
        let recording_phase = recording_phase.clone();
        let epoch = epoch.clone();
        Callback::from(move |_: MouseEvent| {
            *epoch.borrow_mut() += 1;
            if let Err(error) = speech.cancel() {
                log::warn!("Speech cancellation failed: {error}");
            }
            playing.set(false);
            listening.set(false);
            recording_phase.set(RecordingPhase::Idle);
        })
    };
    SpeechSettingsController {
        local,
        tts_feedback,
        stt_feedback,
        listening,
        recording_phase,
        microphone_level,
        playing,
        on_tts_test,
        on_stop_recording,
        on_stt_test,
        on_cancel,
    }
}
