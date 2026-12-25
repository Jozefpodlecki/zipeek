use zipeek_plugin_web::practice::review_slot::*;
use std::rc::Rc;
use zipeek_ui::typography::Typography;

use zipeek_plugin_web::practice::instruction::InstructionIcon;

use zipeek_plugin_web::practice::feedback::ContinueExerciseKind;
use yew::prelude::*;
use zipeek_core::Word;

use zipeek_plugin_web::practice::feedback::ExercisePrimaryAction;
use zipeek_plugin_web::practice::feedback::ExerciseReview;
use zipeek_plugin_web::practice::feedback::FeedbackVerdict;
use zipeek_plugin_web::practice::surface::ExerciseSurface;
use zipeek_plugin_web::speech::ListenButton;
use zipeek_exercises::character_builder::AudioPreference;
use zipeek_exercises::character_builder::CharacterBuilderOptions;

mod character_bank;
mod character_bank_tile;
mod character_slot;
mod controller;
mod drag;
mod selected_characters;
mod state;
mod timing;

use character_bank::CharacterBank;
use controller::{BuilderController, use_builder};
use selected_characters::SelectedCharacters;
use zipeek_exercises::character_builder::BuilderPhase;

use zipeek_exercises::vocabulary_round::*;

#[derive(Properties, PartialEq)]
pub struct CharacterBuilderProps {
    pub word: Word,
    pub words: Rc<Vec<Word>>,
    pub seed: u64,
    pub options: CharacterBuilderOptions,
    pub on_completed: Callback<VocabularyRoundResult>,
    #[prop_or_default]
    pub on_review_change: Callback<bool>,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(CharacterBuilder)]
pub fn character_builder(props: &CharacterBuilderProps) -> Html {
    let BuilderController {
        state,
        bank,
        dragged_tile,
        pointer_drag,
        suppress_click,
        on_check,
        on_drop_tile,
        on_drop_bank,
        on_drag_over: _,
        on_continue,
        on_add_character,
        on_start_character_drag,
        on_end_character_drag,
        on_start_character_pointer,
    } = use_builder(props);
    let capacity = props.word.simplified.chars().count();
    let reviewed = state.reviewed();
    let auto_error = state.phase == BuilderPhase::RetryDelay;
    let leaving = matches!(state.phase, BuilderPhase::Leaving { .. });
    let element_classes_1 = classes!(
        "practice-round",
        "text-center",
        if leaving {
            "practice-round-leaving"
        } else {
            ""
        }
    );
    html! {
        <div
            class={element_classes_1}
            data-exercise="character-builder"
            data-auto-check={props.options.automatic_check.to_string()}
        >
            <ExerciseSurface
                icon={InstructionIcon::Exercise("character-builder")}
                instruction=""
            >
            <h2 class={Typography::PageTitle.class()}>{concise_prompt_meaning(&props.word).unwrap_or_default()}</h2>
            <SelectedCharacters
                state={state.clone()}
                bank={bank.clone()}
                word={props.word.clone()}
                words={props.words.clone()}
                dragged_tile={dragged_tile}
                pointer_drag={pointer_drag}
                suppress_click={suppress_click}
                on_drop={on_drop_tile}
            />
            <CharacterBank
                bank={bank.clone()}
                selected={state.selection.clone()}
                word={props.word.clone()}
                words={props.words.clone()}
                disabled={reviewed || auto_error}
                capacity={capacity}
                on_add={on_add_character}
                on_drag_start={on_start_character_drag}
                on_drag_end={on_end_character_drag}
                on_pointer_start={on_start_character_pointer}
                on_drop={on_drop_bank}
            />
            {if props.options.audio == AudioPreference::Manual {
                html! {
                    <div
                        class="flex justify-center"
                        data-practice-audio=""
                    >
                        <ListenButton hanzi={props.word.simplified.clone()} />
                    </div>
                }
            } else { Html::default() }}
            <div
                class="w-full"
                data-practice-answer-feedback=""
            >
                <ExerciseReviewSlot
                    phase={ReviewPhase::from_reviewed(reviewed)}
                    notice={if auto_error {
                        Some(html! {
                            <span
                                role="status"
                                class="text-sm font-semibold text-ink"
                            >
                                {"Not quite, try another arrangement"}
                            </span>
                        })
                    } else if state.retry_notice && !props.options.automatic_check {
                        Some(html! {
                            <p
                                role="status"
                                data-practice-retry-notice=""
                            >
                                {"Try again"}
                            </p>
                        })
                    } else { None }}
                    actions={if !reviewed && !props.options.automatic_check {
                        html! {
                            <ExercisePrimaryAction
                                label="Check answer"
                                on_activate={on_check}
                                disabled={auto_error || state.selection.len() != capacity}
                                vocabulary=true
                            >
                                {"Check answer"}
                            </ExercisePrimaryAction>
                        }
                    } else { Html::default() }}
                >
                    if let BuilderPhase::Reviewed { correct } | BuilderPhase::Leaving { correct } = state.phase {
                        <ExerciseReview reserved=true verdict={if correct { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} on_continue={on_continue} disabled={leaving} kind={ContinueExerciseKind::CharacterBuilder}>
                            {if correct { Html::default() } else { html! {
                                <p>
                                    {format!("Correct answer: {}", props.word.simplified)}
                                </p>
                            } }}
                        </ExerciseReview>
                    }
                </ExerciseReviewSlot>
            </div>
            <div class="flex flex-wrap items-center justify-between gap-3">
                {for props.children.iter()}
            </div>
            </ExerciseSurface>
        </div>
    }
}
