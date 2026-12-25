use zipeek_plugin_web::practice::review_slot::*;
use zipeek_ui::layout::GridStyle;
use zipeek_ui::typography::Typography;
mod preparation;

pub use preparation::{ListeningRequest, PreparedListening};

use std::rc::Rc;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

use yew::prelude::*;
use zipeek_core::Word;

use crate::settings::use_preferences_service;
use zipeek_pedagogy::learning::assessment::*;

use zipeek_plugin_web::practice::{feedback::*, instruction::InstructionIcon, surface::ExerciseSurface};
use zipeek_plugin_web::speech::PreparedAudioPlayer;

fn meaning(word: &Word) -> &str {
    word.english
        .as_deref()
        .and_then(|gloss| gloss.split('|').next())
        .unwrap_or("")
}

#[derive(Properties, PartialEq)]
pub struct ResumableListeningChoiceProps {
    pub prepared: Rc<PreparedListening>,
    pub on_assessed: Callback<ExerciseAssessment>,
}

#[function_component(ResumableListeningChoice)]
pub fn resumable_listening_choice(props: &ResumableListeningChoiceProps) -> Html {
    let typography = use_preferences_service().exercise_typography();
    let selected = use_state_eq(|| None::<i32>);
    let prompt = &props.prepared;
    let question = &prompt.question;
    let answer = (*selected).and_then(|id| question.grade(id).ok());
    let answered = answer.is_some();
    let correct_word = prompt.word(question.correct_id);
    let continue_session = {
        let on_assessed = props.on_assessed.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(correct) = answer {
                on_assessed.emit(ExerciseAssessment {
                    verdict: if correct {
                        ExerciseVerdict::Correct
                    } else {
                        ExerciseVerdict::Incorrect
                    },
                    attempts: 1,
                    mistakes: u16::from(!correct),
                    hints: 0,
                    assisted: false,
                    item_evidence: Vec::new(),
                });
            }
        })
    };
    html! {
        <div
            data-listening-session=""
            class="w-full"
        >
            <ExerciseSurface
                icon={InstructionIcon::Exercise("listening-choice")}
                instruction="Listen and choose the correct answer"
            >
                <PreparedAudioPlayer
                    pronunciation={prompt.pronunciation.clone()}
                    autoplay={prompt.options.autoplay}
                />
                <div
                    role="group"
                    aria-label="Choose the correct answer"
                    class={GridStyle::ThreeColumns.class()}
                >
                    {for question.choices.iter().map(|choice| {
                        let id = choice.id;
                        let is_selected = *selected == Some(id);
                        let word = prompt.word(id);
                        let appearance = AnswerState::for_choice(answer, is_selected, id == question.correct_id);
                        let selected = selected.clone();
                        let on_choose = Callback::from(move |_: MouseEvent| {
                            if (*selected).is_none() { selected.set(Some(id)); }
                        });
                        html! {
                            <Button
                                key={id}
                                class={classes!("flex", "min-h-24", "flex-col", "items-center", "justify-center", "gap-1", "rounded-xl", "border-2", "p-3", "text-center", "transition-colors", "focus-visible:outline-2", "focus-visible:outline-offset-2", "focus-visible:outline-accent", appearance.class())}
                                pressed={is_selected.to_string()}
                                disabled={answered}
                                on_click={on_choose}
                                data={DataAttributes::default().with("data-listening-choice-id", id.to_string())}
                            >
                                <span
                                    lang="zh-Hans"
                                    class={classes!("font-semibold", typography.tile())}
                                >{&choice.hanzi}</span>
                                if prompt.options.pinyin.visible(answered) {
                                    <span class="text-sm text-accent">{word.map(|word| word.pinyin.as_str()).unwrap_or("")}</span>
                                }
                                if prompt.options.meaning.visible(answered) {
                                    <span class={Typography::Caption.class()}>{word.map(meaning).unwrap_or("")}</span>
                                }
                            </Button>
                        }
                    })}
                </div>
                <div data-listening-feedback="">
                    <ExerciseReviewSlot phase={ReviewPhase::from_reviewed(answer.is_some())}>
                    if let Some(correct) = answer {
                        <ExerciseReview reserved=true verdict={if correct { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} on_continue={continue_session} kind={ContinueExerciseKind::ListeningChoice}>
                            if !correct {
                                <p class="text-sm font-medium">{format!("Correct answer: {}", question.spoken_hanzi)}</p>
                            }
                            if prompt.options.pinyin.visible(true) || prompt.options.meaning.visible(true) {
                                <p class={Typography::BodyMuted.class()}>
                                    {if prompt.options.pinyin.visible(true) { correct_word.map(|word| word.pinyin.as_str()).unwrap_or("") } else { "" }}
                                    {if prompt.options.pinyin.visible(true) && prompt.options.meaning.visible(true) { " · " } else { "" }}
                                    {if prompt.options.meaning.visible(true) { correct_word.map(meaning).unwrap_or("") } else { "" }}
                                </p>
                            }
                        </ExerciseReview>
                    }
                    </ExerciseReviewSlot>
                </div>
            </ExerciseSurface>
        </div>
    }
}
