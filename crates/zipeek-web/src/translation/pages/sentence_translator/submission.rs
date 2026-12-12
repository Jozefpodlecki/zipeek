use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::courses::use_material_repository;
use crate::dictionary::use_word_query_service;
use crate::platform::ai::{AiRuntime, TranslationOutcome, ai_failure_message};

use super::SentenceMode;
use super::generation::GenerationConfiguration;
use super::requests::TranslatorRequests;
use super::state::{TranslatorAction, TranslatorState};

#[hook]
pub fn use_translation_submission(
    ai_client: AiRuntime,
    state: UseReducerHandle<TranslatorState>,
    requests: TranslatorRequests,
    mode: SentenceMode,
    generation: GenerationConfiguration,
    model_ready: bool,
) -> Callback<()> {
    let word_queries = use_word_query_service();
    let courses = use_material_repository();
    Callback::from(move |_: ()| {
        if state.busy
            || !model_ready
            || (mode != SentenceMode::Generate && state.source.trim().is_empty())
            || (mode == SentenceMode::Generate && !generation.ready())
        {
            return;
        }
        if mode != SentenceMode::Generate && state.source.chars().count() > 4000 {
            state.dispatch(TranslatorAction::Fail(
                "Enter a sentence of at most 4,000 characters".to_owned(),
            ));
            return;
        }
        let input = state.source.clone();
        let direction = if mode == SentenceMode::Translate {
            state.direction.code()
        } else {
            "zh-en"
        }
        .to_owned();
        let Some(ticket) = requests.begin_translation() else {
            return;
        };
        state.dispatch(TranslatorAction::BeginRequest);

        let state = state.clone();
        let word_queries = word_queries.clone();
        let courses = courses.clone();
        let ai_client = ai_client.clone();
        let generation = generation.clone();
        spawn_local(async move {
            let input = if mode == SentenceMode::Generate {
                state.dispatch(TranslatorAction::Progress {
                    phase: "Generating example sentence".to_owned(),
                    received_chars: 0,
                });
                let chosen = if generation.grammar.all() {
                    None
                } else {
                    match courses.grammar_catalogue().await {
                        Ok(rows) => {
                            if !ticket.is_current() {
                                return;
                            }
                            let effective = rows
                                .into_iter()
                                .filter(|row| generation.grammar.contains(row.id))
                                .collect::<Vec<_>>();
                            if effective.is_empty() {
                                state.dispatch(TranslatorAction::Fail(
                                    "No selected grammar patterns are available.".to_owned(),
                                ));
                                return;
                            }
                            effective.get((ticket.id() as usize) % effective.len()).cloned()
                        }
                        Err(error) => {
                            if ticket.is_current() {
                                state.dispatch(TranslatorAction::Fail(error.to_string()));
                            }
                            return;
                        }
                    }
                };
                let result = ai_client
                    .generate_sentence(
                        generation.vocabulary.words(),
                        generation.complexity,
                        chosen
                            .as_ref()
                            .map(|row| (row.label.as_str(), row.explanation.as_str())),
                    )
                    .await;
                if !ticket.is_current() {
                    return;
                }
                match result {
                    Ok(sentence) => {
                        state.dispatch(TranslatorAction::GeneratedSource(sentence.clone()));
                        sentence
                    }
                    Err(error) => {
                        state.dispatch(TranslatorAction::Fail(ai_failure_message(error)));
                        return;
                    }
                }
            } else {
                input
            };
            let response = ai_client
                .translate_and_analyze_with_progress(
                    &input,
                    &direction,
                    |phase, received_chars| {
                        if ticket.is_current() {
                            state.dispatch(TranslatorAction::Progress {
                                phase: phase.to_owned(),
                                received_chars,
                            });
                        }
                    },
                )
                .await;
            if !ticket.is_current() {
                return;
            }
            match response {
                Ok(outcome) => {
                    let TranslationOutcome {
                        text,
                        analysis,
                        warning,
                    } = outcome;
                    let mut verified = None;
                    if let Some(ref details) = analysis {
                        let result = word_queries
                            .verify_sentence_vocabulary(&details.vocabulary)
                            .await
                            .map_err(|error| error.to_string());
                        if !ticket.is_current() {
                            return;
                        }
                        verified = Some(result);
                    }
                    state.dispatch(TranslatorAction::Resolve {
                        text,
                        analysis,
                        verified,
                        warning,
                    });
                }
                Err(error) => state.dispatch(TranslatorAction::Fail(ai_failure_message(error))),
            }
        });
    })
}
