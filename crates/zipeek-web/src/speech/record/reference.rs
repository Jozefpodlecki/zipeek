use crate::speech::use_speech_service;
use gloo::timers::callback::Timeout;
use std::cell::Cell;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::console::error_1;
use yew::prelude::*;
use zipeek_browser::local_speech;

use super::audio::AudioResources;
use super::controller::ReferenceStatus;
use super::state::{RecordState, TargetMode};
use crate::dictionary::use_word_query_service;
use crate::dictionary::{ReadingGlyph, aligned_syllables, resolve_text_readings};

pub struct RecordReference {
    pub waveform: Vec<f32>,
    pub status: ReferenceStatus,
    pub glyphs: Vec<ReadingGlyph>,
}

#[derive(Clone, Default)]
enum ReferenceAudio {
    #[default]
    Idle,
    Loading,
    PlaybackOnly,
    Ready(Vec<f32>),
    Failed,
}

#[derive(Clone, Default)]
struct ReferenceView {
    audio: ReferenceAudio,
    glyphs: Vec<ReadingGlyph>,
}

enum ReferenceAction {
    Reset(bool),
    Readings(Vec<ReadingGlyph>),
    Audio(ReferenceAudio),
}

impl Reducible for ReferenceView {
    type Action = ReferenceAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            ReferenceAction::Reset(loading) => {
                next.audio = if loading {
                    ReferenceAudio::Loading
                } else {
                    ReferenceAudio::Idle
                };
                next.glyphs.clear();
            }
            ReferenceAction::Readings(glyphs) => next.glyphs = glyphs,
            ReferenceAction::Audio(audio) => next.audio = audio,
        }
        Rc::new(next)
    }
}

#[hook]
pub fn use_record_reference(
    state: UseReducerHandle<RecordState>,
    retry: u32,
    audio: Rc<RefCell<AudioResources>>,
) -> RecordReference {
    let words = use_word_query_service();
    let speech = use_speech_service();
    let view = use_reducer(ReferenceView::default);
    {
        let words = words.clone();
        let audio = audio.clone();
        let view = view.clone();
        let key = state.target().map(str::to_owned);
        let mode = state.mode;
        let word_numeric = if state.mode == TargetMode::Vocabulary {
            state
                .vocabulary
                .selected()
                .and_then(|word| word.pinyin_numeric.clone())
        } else {
            None
        };
        use_effect_with(
            (
                words.clone(),
                speech.clone(),
                key,
                word_numeric,
                retry,
                mode,
            ),
            move |(words, speech, key, word_numeric, _retry, mode)| {
                let words = words.clone();
                let speech = speech.clone();
                audio.borrow_mut().clear_reference();
                view.dispatch(ReferenceAction::Reset(key.is_some()));
                let pending = Rc::new(Cell::new(true));
                let current = pending.clone();
                let timer = key.as_ref().map(|text| {
                    let text = text.clone();
                    let word_numeric = word_numeric.clone();
                    let words = words.clone();
                    let audio = audio.clone();
                    let view = view.clone();
                    let pending = pending.clone();
                    Timeout::new(
                        if *mode == TargetMode::Vocabulary {
                            0
                        } else {
                            600
                        },
                        move || {
                            let reading_view = view.clone();
                            let reading_text = text.clone();
                            let reading_pending = pending.clone();
                            spawn_local(async move {
                                let resolved = async {
                                    let candidates =
                                        words.text_reading_candidates(&reading_text).await.ok()?;
                                    let mut resolved =
                                        resolve_text_readings(&reading_text, &candidates);
                                    if let Some(numeric) = word_numeric.as_deref()
                                        && let Some(syllables) =
                                            aligned_syllables(&reading_text, numeric)
                                    {
                                        for (glyph, pinyin) in resolved.iter_mut().zip(syllables) {
                                            glyph.pinyin = Some(pinyin);
                                        }
                                    }
                                    Some(resolved)
                                }
                                .await;
                                if reading_pending.get()
                                    && let Some(readings) = resolved
                                {
                                    reading_view.dispatch(ReferenceAction::Readings(readings));
                                }
                            });
                            spawn_local(async move {
                                if let Err(error) = speech.require_waveform().await {
                                    log::warn!("Reference speech unavailable: {error}");
                                    if pending.get() {
                                        view.dispatch(ReferenceAction::Audio(
                                            ReferenceAudio::PlaybackOnly,
                                        ));
                                    }
                                    return;
                                }
                                if !pending.get() {
                                    return;
                                }
                                let result =
                                    local_speech::prepare_record_reference_audio(&text).await;
                                match result {
                                    Ok(prepared) if pending.get() => {
                                        let peaks = prepared.peaks.clone();
                                        audio.borrow_mut().store_reference(prepared);
                                        view.dispatch(ReferenceAction::Audio(
                                            ReferenceAudio::Ready(peaks),
                                        ));
                                    }
                                    Ok(prepared) => local_speech::dispose_matching_audio(&prepared),
                                    Err(error) if pending.get() => {
                                        error_1(&error);
                                        view.dispatch(ReferenceAction::Audio(
                                            ReferenceAudio::Failed,
                                        ));
                                    }
                                    Err(_) => {}
                                }
                            });
                        },
                    )
                });
                move || {
                    current.set(false);
                    drop(timer);
                    audio.borrow_mut().clear_reference();
                }
            },
        );
    }
    let (status, waveform) = match &view.audio {
        ReferenceAudio::Idle => (ReferenceStatus::Idle, Vec::new()),
        ReferenceAudio::Loading => (ReferenceStatus::Loading, Vec::new()),
        ReferenceAudio::PlaybackOnly => (ReferenceStatus::PlaybackOnly, Vec::new()),
        ReferenceAudio::Ready(peaks) => (ReferenceStatus::Ready, peaks.clone()),
        ReferenceAudio::Failed => (ReferenceStatus::Failed, Vec::new()),
    };
    RecordReference {
        waveform,
        status,
        glyphs: view.glyphs.clone(),
    }
}
