use super::images::ImagePreparation;
use super::images::use_quiz_images;
use super::{
    LocalQuizMode, audio::use_quiz_audio, audio_notice::AudioNotice, matching::Matching,
    multiple_choice::MultipleChoice, state::QuizInteractionState,
};
use zipeek_plugin_web::practice::instruction::InstructionIcon;
use zipeek_plugin_web::practice::surface::ExerciseSurface;
use crate::shared::request_lifecycle::use_request_scope;
use gloo::timers::callback::Timeout;
use std::rc::Rc;
use yew::prelude::*;
use zipeek_exercises::local_quiz::*;
use zipeek_pedagogy::learning::assessment::ExerciseAssessment;
use super::super::auto_continue::use_auto_continue;
use zipeek_ui::button::*;
use zipeek_ui::layout::ActivityFrameSize;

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
    pub autoplay_audio: bool,
    #[prop_or_default]
    pub on_ready_change: Option<Callback<bool>>,
    pub on_assessed: Callback<ExerciseAssessment>,
}

#[function_component(LocalQuizSession)]
pub fn local_quiz_session(props: &LocalQuizSessionProps) -> Html {
    let interaction = use_reducer_eq(QuizInteractionState::default);
    let submission_scope = use_request_scope();
    let submitted = use_mut_ref(|| None);
    {
        let submission_scope = submission_scope.clone();
        let submitted = submitted.clone();
        use_effect_with(props.round.clone(), move |_| {
            submission_scope.invalidate();
            submitted.borrow_mut().take();
            || ()
        });
    }
    let round = props.round.clone();
    let audio = use_quiz_audio(round.clone());
    let audio_ready =
        !round.format.needs_audio() || audio.prepared_audio.as_ref().is_some_and(Result::is_ok);
    let (images, retry_images, image_revision) = use_quiz_images(round.clone(), audio_ready);
    {
        let on_ready_change = props.on_ready_change.clone();
        let ready = interaction.ready(&round, props.mode);
        use_effect_with(ready, move |ready| {
            if let Some(callback) = &on_ready_change {
                callback.emit(*ready);
            }
        });
    }
    {
        let interaction = interaction.clone();
        use_effect_with(
            (interaction.last_incorrect(), interaction.wrong_attempts()),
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
            let action = interaction.pick_prompt(&round, left_id);
            interaction.dispatch(action);
        })
    };
    let on_pick_pair = {
        let round = round.clone();
        let interaction = interaction.clone();
        Callback::from(move |right_id: i32| {
            let action = interaction.pick_answer(&round, right_id);
            interaction.dispatch(action);
        })
    };
    let submit = {
        let on_assessed = props.on_assessed.clone();
        let round = round.clone();
        let interaction = interaction.clone();
        let mode = props.mode;
        let matching_mistake_tolerance = props.matching_mistake_tolerance;
        let recognition_eligible = props.recognition_eligible;
        Callback::from(move |()| {
            let question = round.as_ref();
            let Some(assessment) = evaluate(
                question,
                &interaction,
                mode,
                matching_mistake_tolerance,
                recognition_eligible,
            ) else {
                return;
            };
            let Some(ticket) = submission_scope.try_begin() else {
                return;
            };
            *submitted.borrow_mut() = Some(ticket);
            on_assessed.emit(assessment);
        })
    };
    let eligible = audio_ready && matches!(&images, ImagePreparation::Ready(_))
        && interaction.ready(&round, props.mode)
        && (props.mode == LocalQuizMode::Matching
            || interaction.selected().is_some_and(|id| round.grade(id).unwrap_or(false)));
    use_auto_continue(eligible, submit.clone());
    let on_continue = submit.reform(|_: MouseEvent| ());
    let question = round.as_ref();
    let body = if !audio_ready {
        html! { <AudioNotice question={question.clone()} audio={audio.clone()} /> }
    } else if let ImagePreparation::Preparing { completed, total } = &images {
        html! {
            <p
                role="status"
                aria-live="polite"
                class="py-8 text-center text-muted"
            >
                {format!("Preparing images… {completed}/{total}")}
            </p>
        }
    } else if let ImagePreparation::Failed(error) = &images {
        html! {
            <div class="space-y-3">
                <p
                    role="alert"
                    class="text-sm text-muted"
                >{format!("Could not prepare images: {error}")}</p>
                <Button
                    variant={ButtonVariant::CompactSecondary}
                    on_click={retry_images.clone()}
                >
                    {"Retry"}
                </Button>
            </div>
        }
    } else {
        match props.mode {
            LocalQuizMode::MultipleChoice => {
                let urls = match &images {
                    ImagePreparation::Ready(urls) => urls.clone(),
                    _ => Default::default(),
                };
                html! {
                    <MultipleChoice
                        question={question.clone()}
                        key={image_revision}
                        images={urls}
                        on_retry_images={retry_images.clone()}
                        audio={audio.clone()}
                        show_pinyin={props.show_pinyin}
                        play_hanzi_audio={props.play_hanzi_audio}
                        autoplay_audio={props.autoplay_audio}
                        interaction={interaction.clone()}
                        on_continue={on_continue.clone()}
                    />
                }
            }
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
        }
    };
    html! {
        <div
            data-local-quiz=""
            class="w-full"
        >
            <ExerciseSurface
                size={ActivityFrameSize::Wide}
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
