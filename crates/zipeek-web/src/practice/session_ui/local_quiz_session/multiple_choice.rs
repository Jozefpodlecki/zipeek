use super::state::{QuizInteractionAction, QuizInteractionState};
use crate::dictionary::PartOfSpeechBadges;
use crate::practice::session_ui::feedback::ContinueExerciseKind;
use crate::practice::session_ui::feedback::ExerciseReview;
use crate::practice::session_ui::feedback::FeedbackVerdict;
use crate::settings::use_preferences_service;
use yew::prelude::*;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::local_quiz::QuizRound;

#[derive(Properties, PartialEq)]
pub struct MultipleChoiceProps {
    pub question: QuizRound,
    pub quiz_format: String,
    pub interaction: UseReducerHandle<QuizInteractionState>,
    pub on_continue: Callback<MouseEvent>,
}

#[function_component(MultipleChoice)]
pub fn multiple_choice(props: &MultipleChoiceProps) -> Html {
    let typography = use_preferences_service().read().exercise_typography();
    let question = &props.question;
    let interaction = props.interaction.clone();
    let on_continue = props.on_continue.clone();
    let verdict = interaction.selected.and_then(|id| question.grade(id).ok());
    let prompt = question.prompt_for(question.answer());
    let hanzi_prompt = matches!(
        props.quiz_format.as_str(),
        "hanzi-to-meaning" | "hanzi-eng" | "hanzi-to-pinyin"
    );
    html! {
        <div class="space-y-6" data-mcq-exercise="">
            <div class="space-y-3 rounded-xl border border-line bg-raised/60 px-4 py-6 text-center sm:py-8">
                <p lang={if hanzi_prompt {"zh"} else {"en"}}
                    class={classes!("font-semibold", "text-ink", if hanzi_prompt { classes!("font-[family-name:var(--hanzi-font)]", typography.prompt()) } else { classes!("text-2xl", "sm:text-3xl") })}
                    data-mcq-prompt="">{prompt}</p>
                {if matches!(question.format, ExerciseVariant::MultipleChoiceMeaningHanzi | ExerciseVariant::MultipleChoiceMeaningPinyin) {
                    html! { <PartOfSpeechBadges codes={question.answer().parts_of_speech.clone()} /> }
                } else { Html::default() }}
            </div>
            <div role="group" aria-label="Choose the correct answer" class="grid gap-3 sm:grid-cols-2">
                {for question.words.iter().map(|word| {
                    let id = word.id;
                    let is_selected = interaction.selected == Some(id);
                    let is_correct_answer = id == question.answer().id;
                    let interaction_for_click = interaction.clone();
                    let on_pick = Callback::from(move |_: MouseEvent| interaction_for_click.dispatch(QuizInteractionAction::Select(id)));
                    let appearance = match verdict {
                        Some(_) if is_correct_answer => "border-emerald-500 bg-emerald-500/20 text-ink ring-1 ring-emerald-500/60",
                        Some(false) if is_selected => "border-rose-500 bg-rose-500/20 text-ink ring-1 ring-rose-500/60",
                        Some(_) => "border-line bg-raised/60 text-muted",
                        None if is_selected => "border-brand-action bg-accent-soft text-ink ring-2 ring-brand-action/50",
                        None => "border-line bg-raised text-ink hover:border-brand-action hover:bg-accent-soft",
                    };
                    html! {
                        <button type="button" key={id}
                            class={classes!("min-h-20", "rounded-xl", "border-2", "px-5", "py-4", "text-lg", "font-semibold", "transition-[border-color,background-color,box-shadow,transform]", "duration-200", "active:scale-[0.985]", "motion-reduce:transition-none", "focus-visible:outline-2", "focus-visible:outline-accent", appearance)}
                            data-mcq-correct={(verdict.is_some() && is_correct_answer).then_some("")}
                            data-mcq-incorrect={(verdict == Some(false) && is_selected).then_some("")}
                            aria-pressed={is_selected.to_string()}
                            disabled={verdict.is_some()}
                            onclick={on_pick}>
                            <span class={classes!("block", "text-center", if question.format == ExerciseVariant::MultipleChoiceMeaningHanzi { typography.tile() } else { Classes::new() })}>{question.option_for(word)}</span>
                            {if question.format == ExerciseVariant::MultipleChoiceHanziMeaning {
                                html! { <PartOfSpeechBadges codes={word.parts_of_speech.clone()} /> }
                            } else { Html::default() }}
                        </button>
                    }
                })}
            </div>
            {if let Some(correct) = verdict {
                html! {
                    <ExerciseReview verdict={if correct { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} on_continue={on_continue.clone()} kind={ContinueExerciseKind::LocalQuiz}>
                        <div data-mcq-feedback="" class="space-y-2">
                            if !correct {
                                <p class="text-sm text-ink">{format!("Correct answer: {}", question.option_for(question.answer()))}</p>
                            }
                        </div>
                    </ExerciseReview>
                }
            } else { Html::default() }}
        </div>
    }
}
