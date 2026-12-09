use super::{
    LocalQuizMode, assessment,
    audio::use_matching_audio,
    matching::Matching,
    multiple_choice::MultipleChoice,
    state::{QuizInteractionAction, QuizInteractionState},
};
use zipeek_pedagogy::learning::assessment::ExerciseAssessment;
use crate::practice::session_ui::instruction::InstructionIcon;
use crate::practice::session_ui::surface::ExerciseSurface;
use crate::practice::session_ui::surface::ExerciseSurfaceSize;
use gloo::timers::callback::Timeout;
use std::rc::Rc;
use yew::prelude::*;
use zipeek_exercises::local_quiz::{PairAttempt, QuizRound};

#[derive(Properties, PartialEq)]
pub struct LocalQuizSessionProps {
    pub mode: LocalQuizMode,
    pub round: Rc<QuizRound>,
    pub seed: u64,
    pub quiz_format: String,
    pub reverse_matching: bool,
    pub matching_mistake_tolerance: u8,
    pub show_pinyin: bool,
    pub recognition_eligible: bool,
    pub play_hanzi_audio: bool,
    #[prop_or_default]
    pub on_ready_change: Option<Callback<bool>>,
    pub on_assessed: Callback<ExerciseAssessment>,
}

#[function_component(LocalQuizSession)]
pub fn local_quiz_session(props: &LocalQuizSessionProps) -> Html {
    let interaction = use_reducer_eq(QuizInteractionState::default);
    let round = props.round.clone();
    let audio = use_matching_audio(props.quiz_format.clone(), round.clone());
    {
        let on_ready_change = props.on_ready_change.clone();
        let ready = match props.mode {
            LocalQuizMode::Matching => interaction.matched.len() == round.words.len(),
            LocalQuizMode::MultipleChoice => interaction.selected.is_some(),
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
            let question = round.as_ref();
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
            let question = round.as_ref();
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
        let on_assessed = props.on_assessed.clone();
        let round = round.clone();
        let interaction = interaction.clone();
        let mode = props.mode;
        let matching_mistake_tolerance = props.matching_mistake_tolerance;
        let recognition_eligible = props.recognition_eligible;
        Callback::from(move |_: MouseEvent| {
            let question = round.as_ref();
            let Some(assessment) = assessment::evaluate(
                question,
                &interaction,
                mode,
                matching_mistake_tolerance,
                recognition_eligible,
            ) else {
                return;
            };
            on_assessed.emit(assessment);
        })
    };
    let question = round.as_ref();
    let body = match props.mode {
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
