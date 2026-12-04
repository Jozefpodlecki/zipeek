use super::{
    LocalQuizMode, assessment,
    audio::use_matching_audio,
    matching::Matching,
    multiple_choice::MultipleChoice,
    round::use_quiz_round,
    state::{QuizInteractionAction, QuizInteractionState},
};
use crate::practice::session_store::ExerciseAssessment;
use crate::practice::session_ui::instruction::InstructionIcon;
use crate::practice::session_ui::surface::ExerciseSurface;
use crate::practice::session_ui::surface::ExerciseSurfaceSize;
use gloo::timers::callback::Timeout;
use std::collections::HashMap;
use yew::prelude::*;
use zipeek_exercises::local_quiz::{PairAttempt, QuizWord};

#[derive(Properties, PartialEq)]
pub struct LocalQuizSessionProps {
    pub mode: LocalQuizMode,
    pub vocabulary: HashMap<String, String>,
    pub seed: u64,
    pub quiz_format: String,
    pub reverse_matching: bool,
    pub pair_count: u8,
    pub matching_mistake_tolerance: u8,
    pub generated_words: Option<Vec<QuizWord>>,
    pub show_pinyin: bool,
    pub play_hanzi_audio: bool,
    pub on_completed: Callback<()>,
    #[prop_or_default]
    pub on_ready_change: Option<Callback<bool>>,
    #[prop_or_default]
    pub on_assessed: Option<Callback<ExerciseAssessment>>,
}

#[function_component(LocalQuizSession)]
pub fn local_quiz_session(props: &LocalQuizSessionProps) -> Html {
    let interaction = use_reducer_eq(QuizInteractionState::default);
    let round = use_quiz_round(props, interaction.clone());
    let audio = use_matching_audio(props.quiz_format.clone(), (*round).clone());
    {
        let on_ready_change = props.on_ready_change.clone();
        let ready = match &*round {
            Some(Ok(question)) => match props.mode {
                LocalQuizMode::Matching => interaction.matched.len() == question.words.len(),
                LocalQuizMode::MultipleChoice => interaction.selected.is_some(),
            },
            _ => false,
        };
        use_effect_with(ready, move |ready| {
            if let Some(callback) = &on_ready_change {
                callback.emit(*ready);
            }
        });
    }
    {
        let interaction = interaction.clone();
        use_effect_with(
            (interaction.last_incorrect, interaction.wrong_attempts),
            move |(incorrect, _)| {
                let timeout = incorrect.map(|_| {
                    let interaction = interaction.clone();
                    Timeout::new(650, move || {
                        interaction.dispatch(QuizInteractionAction::ClearIncorrect)
                    })
                });
                move || drop(timeout)
            },
        );
    }

    let on_pick_prompt = {
        let round = round.clone();
        let interaction = interaction.clone();
        Callback::from(move |left_id: i32| {
            let Some(right_id) = interaction.selected_right else {
                interaction.dispatch(QuizInteractionAction::PickPrompt(left_id));
                return;
            };
            let Some(Ok(question)) = &*round else {
                return;
            };
            let action = match question.evaluate_pair(&interaction.matched, left_id, right_id) {
                Ok(PairAttempt::Correct) => QuizInteractionAction::PairCorrect(right_id),
                Ok(PairAttempt::AlreadyMatched) => QuizInteractionAction::PairAlreadyMatched,
                Ok(PairAttempt::Incorrect) => {
                    QuizInteractionAction::PairIncorrect(left_id, right_id)
                }
                Err(error) => QuizInteractionAction::PairError(format!(
                    "Cannot validate this pair: {error:?}"
                )),
            };
            interaction.dispatch(action);
        })
    };
    let on_pick_pair = {
        let round = round.clone();
        let interaction = interaction.clone();
        Callback::from(move |right_id: i32| {
            let Some(left_id) = interaction.selected else {
                interaction.dispatch(QuizInteractionAction::PickAnswer(right_id));
                return;
            };
            let Some(Ok(question)) = &*round else {
                return;
            };
            let action = match question.evaluate_pair(&interaction.matched, left_id, right_id) {
                Ok(PairAttempt::Correct) => QuizInteractionAction::PairCorrect(right_id),
                Ok(PairAttempt::AlreadyMatched) => QuizInteractionAction::PairAlreadyMatched,
                Ok(PairAttempt::Incorrect) => {
                    QuizInteractionAction::PairIncorrect(left_id, right_id)
                }
                Err(error) => QuizInteractionAction::PairError(format!(
                    "Cannot validate this pair: {error:?}"
                )),
            };
            interaction.dispatch(action);
        })
    };
    let on_continue = {
        let on_completed = props.on_completed.clone();
        let on_assessed = props.on_assessed.clone();
        let round = round.clone();
        let interaction = interaction.clone();
        let mode = props.mode;
        let matching_mistake_tolerance = props.matching_mistake_tolerance;
        Callback::from(move |_: MouseEvent| {
            let Some(Ok(question)) = &*round else {
                return;
            };
            let Some(assessment) =
                assessment::evaluate(question, &interaction, mode, matching_mistake_tolerance)
            else {
                return;
            };
            if let Some(on_assessed) = &on_assessed {
                on_assessed.emit(assessment);
            } else {
                on_completed.emit(());
            }
        })
    };
    let body = match &*round {
        None => html! { <p role="status">{"Loading vocabulary..."}</p> },
        Some(Err(reason)) => html! { <p role="alert">{reason}</p> },
        Some(Ok(question)) => match props.mode {
            LocalQuizMode::MultipleChoice => html! {
                <MultipleChoice
                    question={question.clone()}
                    quiz_format={props.quiz_format.clone()}
                    interaction={interaction.clone()}
                    on_continue={on_continue.clone()}
                />
            },
            LocalQuizMode::Matching => html! {
                <Matching
                    question={question.clone()}
                    quiz_format={props.quiz_format.clone()}
                    seed={props.seed}
                    reverse_matching={props.reverse_matching}
                    show_pinyin={props.show_pinyin}
                    play_hanzi_audio={props.play_hanzi_audio}
                    interaction={interaction.clone()}
                    audio={audio}
                    on_pick_pair={on_pick_pair}
                    on_pick_prompt={on_pick_prompt}
                    on_continue={on_continue.clone()}
                />
            },
        },
    };
    html! {
        <div data-local-quiz="" class="w-full">
            <ExerciseSurface
                size={ExerciseSurfaceSize::Wide}
                translucent={true}
                icon={if props.mode == LocalQuizMode::Matching {
                    InstructionIcon::Exercise("matching")
                } else { InstructionIcon::Exercise("multiple-choice") }}
                instruction={if props.mode == LocalQuizMode::Matching {
                    if matches!(props.quiz_format.as_str(), "audio-hanzi" | "audio-meaning") { "Listen and match each prompt" } else { "Match each prompt with its answer" }
                } else { "Choose the correct answer" }}
            >
                {body}
            </ExerciseSurface>
        </div>
    }
}
