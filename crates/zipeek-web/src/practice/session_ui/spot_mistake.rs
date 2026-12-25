use zipeek_plugin_web::practice::review_slot::*;
use crate::settings::use_preferences_service;
use std::ops::Deref;
use std::rc::Rc;
use zipeek_exercises::authored::AuthoredOptions;
use zipeek_exercises::spot_mistake::*;
use zipeek_ui::button::Button;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;

use yew::prelude::*;
use zipeek_exercises::spot_mistake::{self, MistakePrompt};

use zipeek_plugin_web::practice::feedback::*;
use zipeek_plugin_web::practice::instruction::InstructionIcon;
use zipeek_plugin_web::practice::surface::ExerciseSurface;
use zipeek_plugin_web::practice::feedback::ContinueExerciseKind;
use crate::shared::ui::ChineseInputMode;
use crate::shared::ui::ChineseTextInput;
use zipeek_pedagogy::learning::assessment::ExerciseAssessment;

#[derive(Properties, PartialEq)]
pub struct SpotMistakeProps {
    pub seed: u64,
    pub options: AuthoredOptions,
    pub on_completed: Callback<()>,
    #[prop_or_default]
    pub on_assessed: Option<Callback<ExerciseAssessment>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct SpotAnswer(SpotState);

impl Deref for SpotAnswer {
    type Target = SpotState;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for SpotAnswer {
    type Action = SpotAction;
    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        next.0.apply(action);
        Rc::new(next)
    }
}

#[function_component(SpotMistake)]
pub fn spot_mistake(props: &SpotMistakeProps) -> Html {
    let typography = use_preferences_service().exercise_typography();
    let prompt: &'static MistakePrompt =
        &spot_mistake::PROMPTS[props.seed as usize % spot_mistake::PROMPTS.len()];
    let answer = use_reducer(SpotAnswer::default);
    {
        let answer = answer.clone();
        use_effect_with(props.seed, move |_| answer.dispatch(SpotAction::Reset));
    }
    let repair_required = props.options.mistake_requires_repair(props.seed);
    let verdict = spot_mistake::grade(prompt, answer.selected, &answer.replacement);
    let on_input = {
        let answer = answer.clone();
        Callback::from(move |value: String| {
            answer.dispatch(SpotAction::Edit(value));
        })
    };
    let on_composition = {
        let answer = answer.clone();
        Callback::from(move |composing: bool| {
            answer.dispatch(SpotAction::Composition(composing));
        })
    };
    let on_check = {
        let answer = answer.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            answer.dispatch(SpotAction::Check { repair_required });
        })
    };
    let on_continue = {
        let on_completed = props.on_completed.clone();
        let on_assessed = props.on_assessed.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(on_assessed) = &on_assessed {
                on_assessed.emit(verdict.assessment(repair_required));
            } else {
                on_completed.emit(());
            }
        })
    };
    html! {
        <div
            class="w-full"
            data-practice-spot-mistake=""
        >
            <ExerciseSurface
                icon={InstructionIcon::Exercise("spot-mistake")}
                instruction={if repair_required { "Find the mistake and enter its correction" } else { "Identify the incorrect phrase" }}
            >
            if props.options.mistake_meaning { <p>{prompt.meaning}</p> }
            <div
                class={FlowStyle::WrappingRow.class()}
                role="group"
                aria-label="Select the incorrect Chinese phrase"
                lang="zh-CN"
            >
                {for prompt.spans.iter().enumerate().map(|(index, span)| {
                    let answer_for_click = answer.clone();
                    let choose = Callback::from(move |_: MouseEvent| answer_for_click.dispatch(SpotAction::Select(index)));
                    html! {
                        <Button
                            key={index.to_string()}
                            on_click={choose}
                            disabled={answer.checked}
                            pressed={(answer.selected == Some(index)).to_string()}
                            class={classes!("rounded-lg", "border", "border-line", "bg-raised", "px-3", "py-3", "text-ink", "disabled:opacity-60", typography.tile())}
                        >
                            <>{span.to_string()}</>
                        </Button>
                    }
                })}
            </div>
            <form
                onsubmit={on_check}
                class="space-y-3"
            >
                if repair_required { <label for="spot-mistake-repair" class="block font-medium">{"Replacement Chinese phrase"}</label>
                <ChineseTextInput
                    id="spot-mistake-repair"
                    aria_label="Replacement Chinese phrase"
                    mode={ChineseInputMode::Hanzi}
                    class={typography.tile()}
                    value={answer.replacement.clone()}
                    on_change={on_input}
                    on_composition={Some(on_composition)}
                    disabled={answer.checked}
                /> }
                <ExerciseReviewSlot
                    phase={ReviewPhase::from_reviewed(answer.checked)}
                    actions={if answer.checked { Html::default() } else { html! { <ExerciseSubmitAction label="Check answer" spot_mistake=true
                        disabled={!answer.can_check(repair_required)} /> } } }
                >
                    if answer.checked {
                        <ExerciseReview reserved=true verdict={if verdict.identified && (!repair_required || verdict.repaired) { FeedbackVerdict::Correct } else if repair_required && (verdict.identified || verdict.repaired) { FeedbackVerdict::Partial } else { FeedbackVerdict::Incorrect }} on_continue={on_continue} kind={ContinueExerciseKind::SpotMistake}>
                    <p>{if verdict.identified { "Mistake identified correctly" } else { "Mistake not identified" }}</p>
                    if repair_required { <p>{if verdict.repaired { "Correction accepted" } else { "Correction not accepted" }}</p> }
                    <p
                        lang="zh-CN"
                        class={typography.tile()}
                    >{spot_mistake::corrected_sentence(prompt, prompt.accepted_replacements[0]).unwrap_or_default()}</p>
                    <p class={Typography::BodyMuted.class()}>{prompt.explanation}</p>
                </ExerciseReview>
                    }
                </ExerciseReviewSlot>
            </form>
            </ExerciseSurface>
        </div>
    }
}
