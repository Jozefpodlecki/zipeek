use super::order::shuffled_indices;
use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;
mod actions;
mod answer_actions;
mod prompt;
mod state;

use zipeek_plugin_web::contexts::speech::use_speech_service;
use actions::use_translation_evaluation;
use answer_actions::AnswerActions;
use prompt::SentencePrompt;
use state::{TranslationAction, TranslationState};

use zipeek_plugin_web::practice::{feedback::*, instruction::InstructionIcon, review_slot::*, surface::ExerciseSurface};
use crate::translation::*;
use yew::prelude::*;
use zipeek_ai_protocol::Sentence;
use zipeek_core::sentence_tiles::*;

#[derive(Properties, PartialEq)]
pub struct TranslationPracticeProps {
    pub sentence: Sentence,
    pub seed: u64,
    #[prop_or_default]
    pub contextual_scene: bool,
    #[prop_or_default]
    pub contextual_image: Option<String>,
    pub show_pinyin: bool,
    pub show_slots: bool,
    pub highlight_boundary_words: bool,
    pub play_source_audio: bool,
    pub on_scored: Callback<bool>,
}

#[function_component(TranslationPractice)]
pub fn translation_practice(props: &TranslationPracticeProps) -> Html {
    let state = use_reducer(TranslationState::default);

    let initial_image = use_state(|| props.contextual_image.clone());
    let placement = use_state(|| {
        if props.contextual_image.is_some() {
            let source = if props.sentence.direction == "zh-to-en" {
                &props.sentence.chinese
            } else {
                &props.sentence.english
            };
            VisualPlacement::weighted(
                props.seed,
                source.chars().count()
                    <= if props.sentence.direction == "zh-to-en" {
                        28
                    } else {
                        110
                    },
            )
        } else {
            VisualPlacement::Backdrop
        }
    });
    let visual = props.contextual_scene.then(|| ActivityVisual {
        placement: *placement,
        asset: props
            .contextual_image
            .clone()
            .or_else(|| (*initial_image).clone())
            .map(|url| VisualAsset {
                url: url.into(),
                alt: "Contextual illustration".into(),
            }),
    });
    let cap_speech = use_speech_service();
    let audio_error = use_state(|| None::<String>);
    let on_play_audio = {
        let speech = cap_speech.clone();
        let chinese = props.sentence.chinese.clone();
        let audio_error = audio_error.clone();
        Callback::from(move |_: MouseEvent| {
            audio_error.set(
                speech
                    .speak_mandarin(&chinese)
                    .err()
                    .map(|error| error.to_string()),
            );
        })
    };
    let actions = use_translation_evaluation(props.sentence.clone(), props.seed, state.clone());
    let checked = state.checked();
    let evaluating = state.busy();
    let selected = &state.selected;
    let evaluation = &state.evaluation;
    let sentence = &props.sentence;
    let source_is_chinese = sentence.direction == "zh-to-en";
    let source = if source_is_chinese {
        &sentence.chinese
    } else {
        &sentence.english
    };
    let target = if source_is_chinese {
        &sentence.english
    } else {
        &sentence.chinese
    };
    let complete = is_complete(selected, sentence.word_bank.len());
    let submitted = assembled_answer_with_separator(
        &sentence.word_bank,
        selected,
        if source_is_chinese { " " } else { "" },
    )
    .unwrap_or_default();
    let positions = canonical_tile_positions(&sentence.word_bank, &sentence.solution);
    let boundary_hints = if props.highlight_boundary_words {
        BoundaryWordHints {
            first: positions.iter().position(|value| *value == Some(0)),
            last: positions
                .iter()
                .position(|value| *value == Some(sentence.word_bank.len().saturating_sub(1))),
        }
    } else {
        BoundaryWordHints::default()
    };
    let tile_order = shuffled_indices(sentence.word_bank.len(), props.seed);
    let on_continue_translation = {
        let on_scored = props.on_scored.clone();
        let correct = evaluation
            .as_ref()
            .and_then(|result| result.as_ref().ok())
            .is_some_and(|result| result.accurate);
        Callback::from(move |_: MouseEvent| on_scored.emit(correct))
    };
    let stimulus = html! {
        <>
            <SentencePrompt
                source={source.clone()}
                source_is_chinese={source_is_chinese}
                audio_enabled={props.play_source_audio && source_is_chinese}
                on_play_audio={on_play_audio.clone()}
                pinyin={if source_is_chinese && props.show_pinyin { sentence.pinyin.clone() } else { String::new() }}
            />
            {if let Some(message) = audio_error.as_ref() {
                html! { <p role="alert" class={Typography::BodyMuted.class()}>{message}</p> }
            } else { Html::default() }}
        </>
    };
    html! {
        <div
            class="w-full"
            data-generated-translation=""
        >
            <ExerciseSurface icon={InstructionIcon::Exercise("sentence-translation")} instruction="Translate the sentence" embedded=true {stimulus} {visual}>
            <span
                class="sr-only"
                data-generated-translation-target=""
            >
                {if source_is_chinese {"English"} else {"Chinese"}}
            </span>
            <SentenceWordBank
                words={sentence.word_bank.clone()}
                boundary_hints={boundary_hints}
                target_language={if source_is_chinese {"en"} else {"zh"}}
                order={tile_order}
                selected={selected.clone()}
                answer_slots={props.show_slots.then_some(sentence.word_bank.len())}
                disabled={checked || evaluating}
                exercise_sizing=true presentation={WordBankPresentation::Compact}
                on_add={{let state = state.clone(); let bank_size = sentence.word_bank.len(); Callback::from(move |index| state.dispatch(TranslationAction::Move { movement: TileMove::Add(index), bank_size }))}}
                on_remove={{let state = state.clone(); let bank_size = sentence.word_bank.len(); Callback::from(move |index| state.dispatch(TranslationAction::Move { movement: TileMove::Remove(index), bank_size }))}}
                on_move_to_end={{let state = state.clone(); let bank_size = sentence.word_bank.len(); Callback::from(move |tile| state.dispatch(TranslationAction::Move { movement: TileMove::End(tile), bank_size }))}}
                on_reorder={{let state = state.clone(); let bank_size = sentence.word_bank.len(); Callback::from(move |(tile, target)| state.dispatch(TranslationAction::Move { movement: TileMove::Before { tile, target }, bank_size }))}}
            />
            <ExerciseReviewSlot
                mode={ReviewMode::Ai}
                phase={if checked { ReviewPhase::Reviewed } else if evaluating { ReviewPhase::Reviewing } else { ReviewPhase::Awaiting }}
                notice={evaluation.as_ref().and_then(|result| result.as_ref().err()).map(|message| html! {
                    <p
                        role="alert"
                        class="text-sm break-words"
                        data-generated-translation-error=""
                    >
                        {format!("Could not evaluate: {message}. Try again.")}
                    </p>
                })}
                actions={html! {
                    <AnswerActions
                        evaluating={evaluating}
                        complete={complete}
                        on_reset={actions.reset.clone()}
                        on_check={actions.check.clone()}
                    />
                }}
            >
                if let Some(Ok(verdict)) = evaluation.as_ref() {
                    <div
                        class="h-full min-h-0"
                        data-generated-translation-next=""
                    >
                        <ExerciseReview reserved=true verdict={if verdict.accurate { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} on_continue={on_continue_translation.clone()}>
                            <div
                                class="space-y-1"
                                data-generated-translation-feedback=""
                                data-generated-translation-result={if verdict.accurate {"correct"} else {"incorrect"}}
                            >
                                if !verdict.feedback.trim().is_empty() && !matches!(verdict.feedback.trim(), "Correct translation." | "Review this translation.") {
                                    <p>{&verdict.feedback}</p>
                                }
                                if !verdict.accurate {
                                    <p class="text-sm"><span class="text-muted">{"Reference: "}</span>{target}</p>
                                }
                                if distinct_suggestion(&verdict.suggested_translation, target, &submitted) {
                                    <p class="text-sm"><span class="text-muted">{"Alternative: "}</span>{&verdict.suggested_translation}</p>
                                }
                            </div>
                        </ExerciseReview>
                    </div>
                }
            </ExerciseReviewSlot>
            </ExerciseSurface>
        </div>
    }
}

fn distinct_suggestion(suggestion: &str, reference: &str, submitted: &str) -> bool {
    let normalize = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let suggestion = normalize(suggestion);
    !suggestion.is_empty()
        && suggestion != normalize(reference)
        && suggestion != normalize(submitted)
}
