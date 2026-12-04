use crate::speech::use_speech_service;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::local_speech::{self, MatchingAudio};
use zipeek_exercises::local_quiz::QuizRound;

#[derive(Clone, PartialEq)]
pub struct AudioPreparation {
    pub prepared_audio: UseStateHandle<Option<Result<Vec<MatchingAudio>, String>>>,
    pub progress: UseStateHandle<usize>,
    pub failed_word: UseStateHandle<Option<(usize, String)>>,
    pub retry: UseStateHandle<u32>,
}

#[hook]
pub fn use_matching_audio(
    quiz_format: String,
    round: Option<Result<QuizRound, String>>,
) -> AudioPreparation {
    let speech = use_speech_service();
    let prepared_audio = use_state(|| None::<Result<Vec<MatchingAudio>, String>>);
    let audio_progress = use_state(|| 0usize);
    let audio_failed_word = use_state(|| None::<(usize, String)>);
    let audio_retry = use_state(|| 0u32);

    {
        let prepared_audio = prepared_audio.clone();
        let audio_progress = audio_progress.clone();
        let audio_failed_word = audio_failed_word.clone();
        use_effect_with(
            (quiz_format, round, *audio_retry),
            move |(token, round, _)| {
                let alive = Rc::new(Cell::new(true));
                let owned = Rc::new(RefCell::new(Vec::<MatchingAudio>::new()));
                prepared_audio.set(None);
                audio_progress.set(0);
                audio_failed_word.set(None);
                let is_audio = matches!(token.as_str(), "audio-hanzi" | "audio-meaning");
                if is_audio {
                    if let Some(Ok(question)) = round {
                        let words = question.words.clone();
                        let pending = alive.clone();
                        let prepared = owned.clone();
                        let result_state = prepared_audio.clone();
                        let progress = audio_progress.clone();
                        let failed_word = audio_failed_word.clone();
                        spawn_local(async move {
                            let mut result = Ok(());
                            if let Err(error) = speech.require_waveform().await {
                                result = Err(error.to_string());
                            } else {
                                for (index, word) in words.iter().enumerate() {
                                    if !pending.get() {
                                        break;
                                    }
                                    match local_speech::prepare_matching_audio(&word.hanzi).await {
                                        Ok(audio) => {
                                            if !pending.get() {
                                                local_speech::dispose_matching_audio(&audio);
                                                break;
                                            }
                                            prepared.borrow_mut().push(audio);
                                            progress.set(index + 1);
                                        }
                                        Err(error) => {
                                            let detail = error.as_string().unwrap_or_else(|| {
                                                "Speech synthesis failed".to_owned()
                                            });
                                            log::error!(
                                                "Audio matching TTS failed for word {} of {} ({}): {}",
                                                index + 1,
                                                words.len(),
                                                word.hanzi,
                                                detail
                                            );
                                            if pending.get() {
                                                failed_word
                                                    .set(Some((index + 1, word.hanzi.clone())));
                                            }
                                            result = Err(
                                                if detail
                                                    .contains("maximum acoustic frames without EOS")
                                                {
                                                    "Speech generation did not finish for this word. Try again or choose different vocabulary.".to_owned()
                                                } else {
                                                    "Could not prepare this audio prompt. Check your speech service and try again.".to_owned()
                                                },
                                            );
                                            break;
                                        }
                                    }
                                }
                            }
                            if pending.get() {
                                result_state.set(Some(result.map(|()| prepared.borrow().clone())));
                            }
                        });
                    }
                }
                move || {
                    alive.set(false);
                    if is_audio {
                        local_speech::cancel();
                    }
                    for audio in owned.borrow().iter() {
                        local_speech::dispose_matching_audio(audio);
                    }
                }
            },
        );
    }

    AudioPreparation {
        prepared_audio,
        progress: audio_progress,
        failed_word: audio_failed_word,
        retry: audio_retry,
    }
}
