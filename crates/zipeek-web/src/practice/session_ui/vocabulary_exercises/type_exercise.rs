use zipeek_application::practice::TypePromptKind;
use crate::settings::use_preferences_service;
use yew::prelude::*;
use zipeek_core::Word;
use zipeek_pedagogy::learning::LearningItem;

use super::super::{
    feedback::{ContinueExercise, ExercisePrimaryAction},
    instruction::InstructionIcon,
    surface::ExerciseSurface,
};
use zipeek_application::practice::AnswerPolicy;
use zipeek_application::practice::TypeExerciseOptions;
use zipeek_application::practice::TypedAnswerKind;
use zipeek_pedagogy::learning::assessment::AssessmentEvidence;
use zipeek_pedagogy::learning::assessment::ExerciseVerdict;
use crate::shared::ui::ChineseInputMode;
use crate::shared::ui::{ChineseTextInput, PinyinInput};

use super::{
    answer::{AnswerAction, AnswerPhase, AnswerState},
    answer_review::VocabularyAnswerReview,
    progress::VocabularyRoundResult,
    type_assessment,
};

#[derive(Properties, PartialEq)]
pub struct TypeExerciseProps {
    pub word: Word,
    pub options: TypeExerciseOptions,
    pub on_completed: Callback<VocabularyRoundResult>,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(TypeExercise)]
pub fn type_exercise(props: &TypeExerciseProps) -> Html {
    let typography = use_preferences_service().exercise_typography();
    let answer = use_reducer(AnswerState::default);
    let input = use_state(String::new);
    let reviewed = matches!(answer.phase, AnswerPhase::Reviewed { .. });
    let kind = props.options.answer_kind;
    let correct = type_assessment::correct(&props.word, kind, input.trim());
    let retry = props.options.answer_policy == AnswerPolicy::RetryUntilCorrect;
    let expected = type_assessment::answer(&props.word, kind).unwrap_or_default();
    let prompt =
        type_assessment::prompt(&props.word, props.options.prompt_kind).unwrap_or_default();
    let placeholder = if props.options.show_hint {
        expected.to_owned()
    } else {
        format!("Type {}", kind.label().to_lowercase())
    };

    let on_input = {
        let input = input.clone();
        let answer = answer.clone();
        Callback::from(move |value: String| {
            input.set(value);
            answer.dispatch(AnswerAction::Edit);
        })
    };
    let on_check = {
        let answer = answer.clone();
        let input = input.clone();
        Callback::from(move |_| {
            answer.dispatch(AnswerAction::Submit { correct, retry });
            if !correct && retry && kind != TypedAnswerKind::Pinyin {
                input.set(String::new());
            }
        })
    };
    let on_commit = {
        let answer = answer.clone();
        let input = input.clone();
        let word = props.word.clone();
        Callback::from(move |value: String| {
            if reviewed {
                return;
            }
            let correct = type_assessment::correct(&word, kind, &value);
            answer.dispatch(AnswerAction::Submit { correct, retry });
            if !correct && retry && kind != TypedAnswerKind::Pinyin {
                input.set(String::new());
            }
        })
    };
    let on_continue = {
        let on_completed = props.on_completed.clone();
        let answer = answer.clone();
        let target = props.word.simplified.clone();
        let learning_item = LearningItem::Vocabulary(props.word.id.as_i32());
        let hint_visible = props.options.show_hint;
        Callback::from(move |_| {
            if let AnswerPhase::Reviewed { correct } = answer.phase {
                let attempts = answer.attempts.clamp(1, u16::MAX as u32) as u16;
                let mistakes = answer.mistakes.min(u16::MAX as u32) as u16;
                let verdict = if !correct {
                    ExerciseVerdict::Incorrect
                } else if mistakes > 0 || hint_visible {
                    ExerciseVerdict::PartiallyCorrect
                } else {
                    ExerciseVerdict::Correct
                };
                on_completed.emit(VocabularyRoundResult {
                    correct,
                    attempts: answer.attempts,
                    mistakes: answer.mistakes,
                    item_evidence: vec![AssessmentEvidence {
                        item: Some(learning_item.clone()),
                        recognition_validated: false,
                        capability: type_assessment::capability(kind),
                        target: target.clone(),
                        verdict,
                        attempts,
                        mistakes,
                        hints: u16::from(hint_visible),
                        assisted: hint_visible,
                    }],
                });
            }
        })
    };

    let mode = match kind {
        TypedAnswerKind::Pinyin => ChineseInputMode::Pinyin,
        TypedAnswerKind::Hanzi | TypedAnswerKind::ChineseMeaning => ChineseInputMode::Hanzi,
        TypedAnswerKind::EnglishGloss => ChineseInputMode::Latin,
    };
    let label = kind.label();
    html! {
        <div
            class="w-full text-center"
            data-exercise="type"
            data-component="type-exercise"
            data-answer-kind={kind.id()}
            data-prompt-kind={props.options.prompt_kind.id()}
        >
            <ExerciseSurface icon={InstructionIcon::Exercise("type")} instruction={format!("Type the {} for the displayed cue.", label.to_lowercase())}>
                <p class={classes!("font-semibold", if props.options.prompt_kind == TypePromptKind::Hanzi { typography.prompt() } else { classes!("text-5xl") })} lang={if props.options.prompt_kind == TypePromptKind::Hanzi {"zh-Hans"} else if props.options.prompt_kind == TypePromptKind::Pinyin {"zh-Latn-pinyin"} else {"en"}}>{prompt}</p>
                {if kind == TypedAnswerKind::Pinyin {
                    html! {
                        <PinyinInput
                            id="type-answer"
                            aria_label={label}
                            value={(*input).clone()}
                            on_change={on_input}
                            on_commit={Some(on_commit)}
                            placeholder={placeholder}
                            disabled={reviewed}
                        />
                    }
                } else {
                    html! {
                        <>
                            <label for="type-answer" class="block text-left text-sm font-semibold">{label}</label>
                            <ChineseTextInput
                                id="type-answer"
                                aria_label={label}
                                {mode}
                                class={if mode == ChineseInputMode::Hanzi { typography.tile() } else { Classes::new() }}
                                value={(*input).clone()}
                                on_change={on_input}
                                on_commit={Some(on_commit)}
                                placeholder={placeholder}
                                disabled={reviewed}
                            />
                        </>
                    }
                }}
                {if let AnswerPhase::Reviewed { correct } = answer.phase {
                    html! {
                        <VocabularyAnswerReview word={props.word.clone()} {correct} />
                    }
                } else { Html::default() }}
                <div class="flex flex-wrap items-center justify-end gap-3">
                    {for props.children.iter()}
                    {if answer.retry_notice {
                        html! { <p class="mr-auto text-practice-incorrect" role="status" data-practice-retry-notice="">{"Try again"}</p> }
                    } else { Html::default() }}
                    {if reviewed {
                        html! {
                            <div data-exercise-continue="">
                                <ContinueExercise on_continue={on_continue} />
                            </div>
                        }
                    } else {
                        html! { <ExercisePrimaryAction label="Check answer" on_activate={on_check} disabled={input.trim().is_empty()} vocabulary=true /> }
                    }}
                </div>
            </ExerciseSurface>
        </div>
    }
}
