use super::reference::use_record_reference;
use crate::shared::request_lifecycle::use_request_scope;
use zipeek_services::speech::SpeechService;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use web_sys::console::error_1;
use zipeek_application::speech::SpeechOperation;

use gloo::timers::callback::Interval;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;
use zipeek_browser::local_speech::{self, AutoStopMode};

use super::audio::AudioResources;
use super::state::{
    Playback, RecordAction, RecordState, RecordingId, RecordingStage, TargetMode, VocabularyTarget,
};
use crate::dictionary::ReadingGlyph;
use crate::dictionary::{LexicalCriteria, PronunciationEligibility, use_word_query_service};

fn public_error(error: JsValue) -> String {
    error_1(&error);
    let message = error.as_string().unwrap_or_default().to_ascii_lowercase();
    if message.contains("permission") || message.contains("notallowed") {
        "Microphone permission was denied. Allow access and try again.".into()
    } else if message.contains("fetch") || message.contains("network") {
        "Cannot reach the local speech server. Check that it is running.".into()
    } else if message.contains("no mandarin")
        || message.contains("no speech")
        || message.contains("empty")
    {
        "No speech was recognized. Try recording again.".into()
    } else {
        "Speech request failed. Check the local service and try again.".into()
    }
}

fn cancel_speech(speech: &SpeechService) {
    if let Err(error) = speech.cancel() {
        log::warn!("Speech cancellation failed: {error}");
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReferenceStatus {
    Idle,
    Loading,
    Ready,
    PlaybackOnly,
    Failed,
}

#[derive(PartialEq)]
pub struct RecordController {
    pub state: UseReducerHandle<RecordState>,
    pub microphone_waveform: Vec<f32>,
    pub reference_waveform: Vec<f32>,
    pub reference_status: ReferenceStatus,
    pub reading_glyphs: Vec<ReadingGlyph>,
    pub recorded_waveform: Vec<f32>,
    pub has_recording: bool,
    pub on_mode: Callback<TargetMode>,
    pub on_sentence: Callback<InputEvent>,
    pub on_criteria: Callback<LexicalCriteria>,
    pub on_eligibility: Callback<PronunciationEligibility>,
    pub on_random: Callback<MouseEvent>,
    pub on_play: Callback<MouseEvent>,
    pub on_retry: Callback<MouseEvent>,
    pub on_record: Callback<MouseEvent>,
    pub on_replay: Callback<MouseEvent>,
    pub on_cancel: Callback<MouseEvent>,
    pub on_download: Callback<MouseEvent>,
}

#[hook]
pub fn use_record_controller() -> RecordController {
    let speech = use_speech_service();
    let words = use_word_query_service();
    let state = use_reducer(RecordState::default);
    let microphone_waveform = use_state(Vec::<f32>::new);
    let retry_epoch = use_state(|| 0_u32);
    let scope = use_request_scope();
    let audio = use_mut_ref(AudioResources::default);

    {
        let dispatch = state.dispatcher();
        let pending = match &state.vocabulary {
            VocabularyTarget::Pending { previous } => Some(*previous),
            _ => None,
        };
        use_effect_with(
            (
                words,
                state.mode,
                state.criteria.clone(),
                state.eligibility,
                state.selection_revision,
            ),
            move |(words, mode, criteria, eligibility, revision)| {
                let active = Rc::new(Cell::new(true));
                if *mode == TargetMode::Vocabulary {
                    if let Some(previous) = pending {
                        let pending = active.clone();
                        let words = words.clone();
                        let criteria = criteria.clone();
                        let eligibility = *eligibility;
                        let revision = *revision;
                        spawn_local(async move {
                            let result = words
                                .random_lexical_word(&criteria, Some(eligibility), previous)
                                .await;
                            if pending.get() {
                                dispatch.dispatch(RecordAction::VocabularyLoaded(revision, result));
                            }
                        });
                    }
                }
                move || active.set(false)
            },
        );
    }
    {
        let state = state.clone();
        let level = microphone_waveform.clone();
        use_effect_with((state.stage, state.mode), move |(phase, _mode)| {
            let interval = if *phase == RecordingStage::Recording {
                let meter = level.clone();
                Some(Interval::new(80, move || {
                    if local_speech::microphone_auto_stop_tick()
                        || local_speech::microphone_processing()
                    {
                        state.dispatch(RecordAction::Recognizing);
                    } else {
                        meter.set(local_speech::microphone_waveform().unwrap_or_default());
                    }
                }))
            } else {
                level.set(Vec::new());
                None
            };
            move || drop(interval)
        });
    }
    {
        let scope = scope.clone();
        let speech = speech.clone();
        use_effect_with((), move |_| {
            move || {
                scope.invalidate();
                cancel_speech(&speech);
            }
        });
    }
    let reference = use_record_reference(state.clone(), *retry_epoch, audio.clone());
    let reference_waveform = reference.waveform;
    let reference_status = reference.status;
    let reading_glyphs = reference.glyphs;
    let on_mode = {
        let speech = speech.clone();
        let state = state.clone();
        let scope = scope.clone();
        let audio = audio.clone();
        Callback::from(move |mode: TargetMode| {
            if mode == state.mode {
                return;
            }
            scope.invalidate();
            audio.borrow_mut().clear();
            cancel_speech(&speech);
            state.dispatch(RecordAction::ChangeMode(mode));
        })
    };
    let on_sentence = {
        let speech = speech.clone();
        let state = state.clone();
        let scope = scope.clone();
        let audio = audio.clone();
        Callback::from(move |event: InputEvent| {
            let Some(target) = event.target() else {
                return;
            };
            let Ok(target) = target.dyn_into::<HtmlTextAreaElement>() else {
                return;
            };
            let value = target.value();
            if value.chars().count() > 200 {
                return;
            }
            scope.invalidate();
            audio.borrow_mut().clear();
            cancel_speech(&speech);
            state.dispatch(RecordAction::ChangeSentence(value));
        })
    };
    let on_criteria = {
        let state = state.clone();
        let scope = scope.clone();
        let audio = audio.clone();
        let speech = speech.clone();
        Callback::from(move |criteria: LexicalCriteria| {
            if criteria == state.criteria
                || state.mode != TargetMode::Vocabulary
                || state.stage != RecordingStage::Idle
                || state.playback != Playback::None
            {
                return;
            }
            scope.invalidate();
            audio.borrow_mut().clear();
            cancel_speech(&speech);
            state.dispatch(RecordAction::ChangeCriteria(criteria));
        })
    };
    let on_eligibility = {
        let state = state.clone();
        let scope = scope.clone();
        let audio = audio.clone();
        let speech = speech.clone();
        Callback::from(move |eligibility: PronunciationEligibility| {
            if eligibility == state.eligibility
                || state.mode != TargetMode::Vocabulary
                || state.stage != RecordingStage::Idle
                || state.playback != Playback::None
            {
                return;
            }
            scope.invalidate();
            audio.borrow_mut().clear();
            cancel_speech(&speech);
            state.dispatch(RecordAction::ChangeEligibility(eligibility));
        })
    };
    let on_random = {
        let speech = speech.clone();
        let state = state.clone();
        let scope = scope.clone();
        let audio = audio.clone();
        Callback::from(move |_: MouseEvent| {
            if state.mode != TargetMode::Vocabulary
                || state.vocabulary.is_pending()
                || state.stage != RecordingStage::Idle
                || state.playback != Playback::None
            {
                return;
            }
            scope.invalidate();
            audio.borrow_mut().clear();
            cancel_speech(&speech);
            state.dispatch(RecordAction::NextWord);
        })
    };
    let on_play = {
        let state = state.clone();
        let scope = scope.clone();
        let audio = audio.clone();
        let speech = speech.clone();
        Callback::from(move |_: MouseEvent| {
            if state.playback.is_reference() {
                scope.invalidate();
                cancel_speech(&speech);
                state.dispatch(RecordAction::Cancel);
                return;
            }
            if state.stage != RecordingStage::Idle
                || state.playback != Playback::None
                || matches!(
                    reference_status,
                    ReferenceStatus::Idle | ReferenceStatus::Loading
                )
            {
                return;
            }
            let Some(text) = state.target().map(str::to_owned) else {
                return;
            };
            let prepared = audio.borrow().reference();
            let Some(ticket) = scope.try_begin() else {
                return;
            };
            state.dispatch(RecordAction::BeginPlayback(Playback::Reference(None)));
            let state = state.clone();
            let speech = speech.clone();
            spawn_local(async move {
                if !ticket.is_current() {
                    return;
                }
                let result = match prepared {
                    Some(prepared) => {
                        local_speech::play_prepared_reference(&prepared, |playback| {
                            if ticket.is_current() {
                                state.dispatch(RecordAction::PlaybackStarted(playback));
                            } else {
                                playback.stop();
                            }
                        })
                        .await
                        .map_err(public_error)
                    }
                    None => match speech.speak_mandarin_tracked(&text) {
                        Ok(completion) => match completion.await {
                            Ok(result) => result.map_err(|error| error.to_string()),
                            Err(_) => Err("Reference playback was interrupted".to_owned()),
                        },
                        Err(error) => Err(error.to_string()),
                    },
                };
                if ticket.complete() {
                    state.dispatch(RecordAction::EndPlayback(result.err()));
                }
            });
        })
    };
    let on_retry = {
        let retry_epoch = retry_epoch.clone();
        Callback::from(move |_: MouseEvent| retry_epoch.set((*retry_epoch).wrapping_add(1)))
    };
    let on_record = {
        let speech = speech.clone();
        let state = state.clone();
        let scope = scope.clone();
        let audio = audio.clone();
        Callback::from(move |_: MouseEvent| {
            if state.stage == RecordingStage::Recording {
                if local_speech::finish_microphone_recording() {
                    state.dispatch(RecordAction::Recognizing);
                }
                return;
            }
            if state.stage != RecordingStage::Idle
                || state.playback != Playback::None
                || state.target().is_none()
            {
                return;
            }
            let Some(ticket) = scope.try_begin() else {
                return;
            };
            let request = ticket.id();
            audio.borrow_mut().clear_recording();
            cancel_speech(&speech);
            state.dispatch(RecordAction::BeginRecording);
            let state = state.clone();
            let audio = audio.clone();
            let auto_mode = match state.mode {
                TargetMode::Vocabulary => AutoStopMode::HskWord,
                TargetMode::Sentence | TargetMode::Live => AutoStopMode::CustomSentence,
            };
            let speech = speech.clone();
            spawn_local(async move {
                if let Err(error) = speech.stt_provider(SpeechOperation::RecordedAudio).await {
                    if ticket.complete() {
                        state.dispatch(RecordAction::CompleteRecording {
                            transcript: Err(error.to_string()),
                            recording_id: None,
                        });
                    }
                    return;
                }
                if !ticket.is_current() {
                    return;
                }
                let result = local_speech::transcribe_microphone_with_auto_stop(auto_mode).await;
                if !ticket.complete() {
                    return;
                }
                match result {
                    Ok(result) => {
                        audio.borrow_mut().store(RecordingId(request), result.wav);
                        state.dispatch(RecordAction::CompleteRecording {
                            transcript: result.transcript.map_err(public_error),
                            recording_id: Some(RecordingId(request)),
                        });
                    }
                    Err(error) => state.dispatch(RecordAction::CompleteRecording {
                        transcript: Err(public_error(error)),
                        recording_id: None,
                    }),
                }
            });
        })
    };
    let on_replay = {
        let speech = speech.clone();
        let state = state.clone();
        let scope = scope.clone();
        let audio = audio.clone();
        Callback::from(move |_: MouseEvent| {
            if state.playback.is_recording() {
                scope.invalidate();
                cancel_speech(&speech);
                state.dispatch(RecordAction::Cancel);
                return;
            }
            if state.stage != RecordingStage::Idle || state.playback != Playback::None {
                return;
            }
            let wav = audio.borrow().replay(state.recording_id);
            let Some(wav) = wav else {
                return;
            };
            let Some(ticket) = scope.try_begin() else {
                return;
            };
            state.dispatch(RecordAction::BeginPlayback(Playback::Recording(None)));
            let state = state.clone();
            spawn_local(async move {
                if !ticket.is_current() {
                    return;
                }
                let result = local_speech::play_recorded_wav(wav.as_ref(), |playback| {
                    if ticket.is_current() {
                        state.dispatch(RecordAction::PlaybackStarted(playback));
                    } else {
                        playback.stop();
                    }
                })
                .await;
                if ticket.complete() {
                    state.dispatch(RecordAction::EndPlayback(result.err().map(public_error)));
                }
            });
        })
    };
    let on_cancel = {
        let speech = speech.clone();
        let state = state.clone();
        let scope = scope.clone();
        Callback::from(move |_: MouseEvent| {
            scope.invalidate();
            cancel_speech(&speech);
            state.dispatch(RecordAction::Cancel);
        })
    };
    let on_download = {
        let state = state.clone();
        let audio = audio.clone();
        Callback::from(move |_: MouseEvent| {
            if state.stage != RecordingStage::Idle {
                return;
            }
            if let Some(wav) = audio.borrow().replay(state.recording_id) {
                if let Err(error) = local_speech::download_recorded_wav(wav.as_ref()) {
                    state.dispatch(RecordAction::Error(public_error(error)));
                }
            }
        })
    };
    let recorded_waveform = audio.borrow().waveform(state.recording_id);
    let has_recording = audio.borrow().replay(state.recording_id).is_some();
    RecordController {
        state,
        microphone_waveform: (*microphone_waveform).clone(),
        reference_waveform,
        reference_status,
        reading_glyphs,
        recorded_waveform,
        has_recording,
        on_mode,
        on_sentence,
        on_criteria,
        on_eligibility,
        on_random,
        on_play,
        on_retry,
        on_record,
        on_replay,
        on_cancel,
        on_download,
    }
}
