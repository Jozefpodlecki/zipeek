use crate::platform::ai::ai_failure_message;
use crate::platform::ai::use_ai_runtime;
use futures::future::{AbortHandle, Abortable};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_ai_protocol::{Sentence, evaluation_messages_for_direction, parse_evaluation};
use zipeek_core::sentence_tiles::assembled_answer_with_separator;
use zipeek_exercises::translation::TranslationDirection;

use crate::platform::ai::TranslationTask;

use super::state::{TranslationAction, TranslationState};

pub struct EvaluationActions {
    pub check: Callback<MouseEvent>,
    pub reset: Callback<MouseEvent>,
}

#[hook]
pub fn use_translation_evaluation(
    sentence: Sentence,
    seed: u64,
    state: UseReducerHandle<TranslationState>,
) -> EvaluationActions {
    let ai_client = use_ai_runtime();
    let active_task = use_mut_ref(|| None::<AbortHandle>);
    {
        let state = state.clone();
        let active_task = active_task.clone();
        use_effect_with((sentence.clone(), seed), move |_| {
            state.dispatch(TranslationAction::Reset);
            move || {
                if let Some(task) = active_task.borrow_mut().take() {
                    task.abort();
                }
            }
        });
    }
    let reset = {
        let state = state.clone();
        let active_task = active_task.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(task) = active_task.borrow_mut().take() {
                task.abort();
            }
            state.dispatch(TranslationAction::Reset);
        })
    };
    let check = {
        let ai_client = ai_client.clone();
        let state = state.clone();
        let active_task = active_task.clone();
        Callback::from(move |_: MouseEvent| {
            if state.busy() || state.checked() {
                return;
            }
            let Some(direction) = TranslationDirection::from_code(&sentence.direction) else {
                return;
            };
            let (source, target, separator) = if sentence.direction == "zh-to-en" {
                (sentence.chinese.clone(), sentence.english.clone(), " ")
            } else {
                (sentence.english.clone(), sentence.chinese.clone(), "")
            };
            let Some(answer) =
                assembled_answer_with_separator(&sentence.word_bank, &state.selected, separator)
            else {
                return;
            };
            let config = ai_client.configuration();
            let request_id = state.revision.wrapping_add(1);
            state.dispatch(TranslationAction::Begin);
            let state = state.clone();
            let ai_client = ai_client.clone();
            let (abort, registration) = AbortHandle::new_pair();
            if let Some(previous) = active_task.borrow_mut().replace(abort) {
                previous.abort();
            }
            let operation = async move {
                let result = if config.model.trim().is_empty() {
                    Err("Configure an AI model in Settings to check this translation".to_owned())
                } else {
                    ai_client
                        .complete_sentence_exercise(
                            &config.url,
                            &config.model,
                            evaluation_messages_for_direction(direction, &source, &target, &answer),
                            TranslationTask::Evaluation,
                        )
                        .await
                        .map_err(ai_failure_message)
                        .and_then(|raw| parse_evaluation(&raw))
                };
                state.dispatch(TranslationAction::Evaluated { request_id, result });
            };
            spawn_local(async move {
                let _ = Abortable::new(operation, registration).await;
            });
        })
    };
    EvaluationActions { check, reset }
}
