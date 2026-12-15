use gloo::timers::callback::Interval;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use super::state::{SpeechSettingsAction, SpeechSettingsState};
use zipeek_services::speech::SpeechService;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use zipeek_application::speech::SpeechOperation;

pub const VOICE_SAMPLE: &str = "今天天气晴朗。";

#[derive(Default)]
struct RequestGate {
    generation: u64,
    active: Option<u64>,
}

impl RequestGate {
    fn start(&mut self) -> Option<u64> {
        if self.active.is_some() {
            return None;
        }
        self.generation = self.generation.wrapping_add(1);
        self.active = Some(self.generation);
        self.active
    }

    fn is_active(&self, ticket: u64) -> bool {
        self.active == Some(ticket)
    }

    fn finish(&mut self, ticket: u64) -> bool {
        if !self.is_active(ticket) {
            return false;
        }
        self.active = None;
        true
    }

    fn cancel(&mut self) -> Option<u64> {
        self.active.take()
    }
}

fn cancel_speech(speech: &SpeechService) {
    if let Err(error) = speech.cancel() {
        log::warn!("Speech cancellation failed: {error}");
    }
}

pub struct SpeechSettingsController {
    pub state: SpeechSettingsState,
    pub on_tts_test: Callback<MouseEvent>,
    pub on_stop_recording: Callback<MouseEvent>,
    pub on_stt_test: Callback<MouseEvent>,
    pub on_cancel: Callback<MouseEvent>,
}

#[hook]
pub fn use_speech_settings_controller() -> SpeechSettingsController {
    let speech = use_speech_service();
    let state = use_reducer_eq(SpeechSettingsState::default);
    let gate = use_mut_ref(RequestGate::default);

    {
        let speech = speech.clone();
        let dispatch = state.dispatcher();
        let gate = gate.clone();
        use_effect_with(state.phase.microphone_poll_ticket(), move |ticket| {
            let timer = ticket.map(|ticket| {
                Interval::new(80, move || {
                    if gate.borrow().is_active(ticket) {
                        dispatch.dispatch(SpeechSettingsAction::MicrophoneObserved(
                            ticket,
                            speech.microphone_status(),
                        ));
                    }
                })
            });
            move || drop(timer)
        });
    }

    {
        let speech = speech.clone();
        let gate = gate.clone();
        use_effect_with((), move |_| {
            move || {
                if gate.borrow_mut().cancel().is_some() {
                    cancel_speech(&speech);
                }
            }
        });
    }

    let on_tts_test = {
        let speech = speech.clone();
        let dispatch = state.dispatcher();
        let gate = gate.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(ticket) = gate.borrow_mut().start() else {
                return;
            };
            dispatch.dispatch(SpeechSettingsAction::PlaybackRequested(ticket));
            let completion = speech.speak_mandarin_tracked_with_reading(
                VOICE_SAMPLE,
                "jin1 tian1 tian1 qi4 qing2 lang3",
            );
            let speech = speech.clone();
            let dispatch = dispatch.clone();
            let gate = gate.clone();
            spawn_local(async move {
                let result = match completion {
                    Ok(playback) => {
                        let playback_ticket = playback.ticket;
                        playback
                            .completed()
                            .await
                            .map(|()| speech.pronunciation_source(playback_ticket))
                    }
                    Err(error) => Err(error),
                };
                if gate.borrow_mut().finish(ticket) {
                    dispatch.dispatch(SpeechSettingsAction::PlaybackCompleted(ticket, result));
                }
            });
        })
    };

    let on_stt_test = {
        let speech = speech.clone();
        let dispatch = state.dispatcher();
        let gate = gate.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(ticket) = gate.borrow_mut().start() else {
                return;
            };
            dispatch.dispatch(SpeechSettingsAction::RecognitionRequested(ticket));
            let speech = speech.clone();
            let dispatch = dispatch.clone();
            let gate = gate.clone();
            spawn_local(async move {
                let provider = speech.stt_provider(SpeechOperation::Microphone).await;
                if !gate.borrow().is_active(ticket) {
                    return;
                }
                let result = match provider {
                    Ok(provider) => {
                        let provider_dispatch = dispatch.clone();
                        speech
                            .recognize_microphone(provider, move |provider| {
                                provider_dispatch.dispatch(
                                    SpeechSettingsAction::RecognitionProviderSelected(
                                        ticket, provider,
                                    ),
                                );
                            })
                            .await
                    }
                    Err(error) => Err(error),
                };
                if gate.borrow_mut().finish(ticket) {
                    dispatch.dispatch(SpeechSettingsAction::RecognitionCompleted(ticket, result));
                }
            });
        })
    };

    let on_stop_recording = {
        let speech = speech.clone();
        let dispatch = state.dispatcher();
        let gate = gate.clone();
        let ticket = state.phase.recording_ticket();
        Callback::from(move |_: MouseEvent| {
            let Some(ticket) = ticket else {
                return;
            };
            if gate.borrow().is_active(ticket) && speech.finish_microphone_recording() {
                dispatch.dispatch(SpeechSettingsAction::RecordingStopped(ticket));
            }
        })
    };

    let on_cancel = {
        let dispatch = state.dispatcher();
        let gate = gate.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(ticket) = gate.borrow_mut().cancel() else {
                return;
            };
            cancel_speech(&speech);
            dispatch.dispatch(SpeechSettingsAction::Cancelled(ticket));
        })
    };

    SpeechSettingsController {
        state: (*state).clone(),
        on_tts_test,
        on_stop_recording,
        on_stt_test,
        on_cancel,
    }
}
