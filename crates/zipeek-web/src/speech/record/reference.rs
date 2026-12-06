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
    pub waveform: UseStateHandle<Vec<f32>>,
    pub status: UseStateHandle<ReferenceStatus>,
    pub glyphs: UseStateHandle<Vec<ReadingGlyph>>,
}

#[hook]
pub fn use_record_reference(
    state: UseReducerHandle<RecordState>,
    retry: u32,
    audio: Rc<RefCell<AudioResources>>,
) -> RecordReference {
    let words = use_word_query_service();
    let speech = use_speech_service();
    let reference_waveform = use_state(Vec::<f32>::new);
    let reference_status = use_state(|| ReferenceStatus::Idle);
    let reading_glyphs = use_state(Vec::<ReadingGlyph>::new);
    {
        let words = words.clone();
        let audio = audio.clone();
        let reference_waveform = reference_waveform.clone();
        let reference_status = reference_status.clone();
        let reading_glyphs = reading_glyphs.clone();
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
            (key, word_numeric, retry, mode),
            move |(key, word_numeric, _retry, mode)| {
                audio.borrow_mut().clear_reference();
                reference_waveform.set(Vec::new());
                reading_glyphs.set(Vec::new());
                reference_status.set(if key.is_some() {
                    ReferenceStatus::Loading
                } else {
                    ReferenceStatus::Idle
                });
                let pending = Rc::new(Cell::new(true));
                let current = pending.clone();
                let timer = key.as_ref().map(|text| {
                    let text = text.clone();
                    let word_numeric = word_numeric.clone();
                    let words = words.clone();
                    let audio = audio.clone();
                    let reference_waveform = reference_waveform.clone();
                    let reference_status = reference_status.clone();
                    let reading_glyphs = reading_glyphs.clone();
                    let pending = pending.clone();
                    Timeout::new(
                        if *mode == TargetMode::Vocabulary {
                            0
                        } else {
                            600
                        },
                        move || {
                            let reading_text = text.clone();
                            let reading_pending = pending.clone();
                            spawn_local(async move {
                                let resolved = async {
                                    let candidates =
                                        words.text_reading_candidates(&reading_text).await.ok()?;
                                    let mut resolved =
                                        resolve_text_readings(&reading_text, &candidates);
                                    if let Some(numeric) = word_numeric.as_deref() {
                                        if let Some(syllables) =
                                            aligned_syllables(&reading_text, numeric)
                                        {
                                            for (glyph, pinyin) in
                                                resolved.iter_mut().zip(syllables)
                                            {
                                                glyph.pinyin = Some(pinyin);
                                            }
                                        }
                                    }
                                    Some(resolved)
                                }
                                .await;
                                if reading_pending.get() {
                                    if let Some(readings) = resolved {
                                        reading_glyphs.set(readings);
                                    }
                                }
                            });
                            spawn_local(async move {
                                if let Err(error) = speech.require_waveform().await {
                                    log::warn!("Reference speech unavailable: {error}");
                                    if pending.get() {
                                        reference_status.set(ReferenceStatus::PlaybackOnly);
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
                                        reference_waveform.set(prepared.peaks.clone());
                                        audio.borrow_mut().store_reference(prepared);
                                        reference_status.set(ReferenceStatus::Ready);
                                    }
                                    Ok(prepared) => local_speech::dispose_matching_audio(&prepared),
                                    Err(error) if pending.get() => {
                                        error_1(&error);
                                        reference_status.set(ReferenceStatus::Failed);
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
                }
            },
        );
    }
    RecordReference {
        waveform: reference_waveform,
        status: reference_status,
        glyphs: reading_glyphs,
    }
}
