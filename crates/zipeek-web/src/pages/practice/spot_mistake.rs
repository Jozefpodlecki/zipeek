use std::rc::Rc;

use yew::prelude::*;
use zipeek_exercises::spot_mistake::{self, MistakePrompt};

use super::feedback::{ExerciseReview, ExerciseSubmitAction, FeedbackVerdict};
use super::instruction::InstructionIcon;
use super::surface::ExerciseSurface;
use crate::{
    components::input::{ChineseInputMode, ChineseTextInput},
    pages::practice::feedback::ContinueExerciseKind,
    services::practice_session_store::{ExerciseAssessment, ExerciseVerdict},
};

#[derive(Properties, PartialEq)]
pub struct SpotMistakeProps {
    pub seed: u64,
    pub(crate) options: crate::models::AuthoredOptions,
    pub on_completed: Callback<()>,
    #[prop_or_default]
    pub on_assessed: Option<Callback<ExerciseAssessment>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct SpotAnswer {
    selected: Option<usize>,
    replacement: String,
    checked: bool,
    composing: bool,
}

enum SpotAction {
    Reset,
    Select(usize),
    Edit(String),
    Composition(bool),
    Check { repair_required: bool },
}

impl Reducible for SpotAnswer {
    type Action = SpotAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            SpotAction::Reset => next = Self::default(),
            SpotAction::Select(index) if !next.checked => next.selected = Some(index),
            SpotAction::Edit(value) if !next.checked => next.replacement = value,
            SpotAction::Composition(composing) => next.composing = composing,
            SpotAction::Check { repair_required }
                if next.selected.is_some()
                    && (!repair_required || !next.replacement.trim().is_empty())
                    && !next.composing =>
            {
                next.checked = true
            }
            _ => {}
        }
        Rc::new(next)
    }
}

#[function_component(SpotMistake)]
pub fn spot_mistake(props: &SpotMistakeProps) -> Html {
    let typography = crate::hooks::use_app_environment().preferences.read().exercise_typography();
    let prompt: &'static MistakePrompt =
        &spot_mistake::PROMPTS[props.seed as usize % spot_mistake::PROMPTS.len()];
    let answer = use_reducer(SpotAnswer::default);
    {
        let answer = answer.clone();
        use_effect_with(props.seed, move |_| answer.dispatch(SpotAction::Reset));
    }
    let repair_required = props.options.mistake_mode == 0 || (props.options.mistake_mode == 2 && props.seed % 2 == 0);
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
        let identified = verdict.identified;
        let repaired = verdict.repaired;
        Callback::from(move |_: MouseEvent| {
            if let Some(on_assessed) = &on_assessed {
                on_assessed.emit(ExerciseAssessment {
                    verdict: if !repair_required { if identified { ExerciseVerdict::Correct } else { ExerciseVerdict::Incorrect } } else { match (identified, repaired) {
                        (true, true) => ExerciseVerdict::Correct,
                        (false, false) => ExerciseVerdict::Incorrect,
                        _ => ExerciseVerdict::PartiallyCorrect,
                    } },
                    attempts: 1,
                    mistakes: u16::from(!identified) + u16::from(repair_required && !repaired),
                    hints: 0,
                    assisted: false,
                    item_evidence: Vec::new(),
                });
            } else {
                on_completed.emit(());
            }
        })
    };
    html! {
        <div class="w-full" data-practice-spot-mistake="">
            <ExerciseSurface icon={InstructionIcon::Exercise("spot-mistake")} instruction={if repair_required { "Find the mistake and enter its correction" } else { "Identify the incorrect phrase" }}>
            if props.options.mistake_meaning { <p>{prompt.meaning}</p> }
            <div class="flex flex-wrap gap-2" role="group" aria-label="Select the incorrect Chinese phrase" lang="zh-CN">
                {for prompt.spans.iter().enumerate().map(|(index, span)| {
                    let answer_for_click = answer.clone();
                    let choose = Callback::from(move |_: MouseEvent| answer_for_click.dispatch(SpotAction::Select(index)));
                    html! {
                        <button key={index.to_string()} type="button" onclick={choose}
                            disabled={answer.checked} aria-pressed={(answer.selected == Some(index)).to_string()}
                            class={classes!("rounded-lg", "border", "border-line", "bg-raised", "px-3", "py-3", "text-ink", "disabled:opacity-60", typography.tile())}>
                            {span.to_string()}
                        </button>
                    }
                })}
            </div>
            <form onsubmit={on_check} class="space-y-3">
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
                {if !answer.checked { html! {
                    <ExerciseSubmitAction label="Check answer" spot_mistake=true
                        disabled={answer.selected.is_none() || (repair_required && answer.replacement.trim().is_empty()) || answer.composing} />
                }} else { Html::default() }}
            </form>
            {if answer.checked { html! {
                <ExerciseReview verdict={if verdict.identified && (!repair_required || verdict.repaired) { FeedbackVerdict::Correct } else if repair_required && (verdict.identified || verdict.repaired) { FeedbackVerdict::Partial } else { FeedbackVerdict::Incorrect }} on_continue={on_continue} kind={ContinueExerciseKind::SpotMistake}>
                    <p>{if verdict.identified { "Mistake identified correctly" } else { "Mistake not identified" }}</p>
                    if repair_required { <p>{if verdict.repaired { "Correction accepted" } else { "Correction not accepted" }}</p> }
                    <p lang="zh-CN" class={typography.tile()}>{spot_mistake::corrected_sentence(prompt, prompt.accepted_replacements[0]).unwrap_or_default()}</p>
                    <p class="text-sm text-muted">{prompt.explanation}</p>
                </ExerciseReview>
            }} else { Html::default() }}
            </ExerciseSurface>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn submit_requires_selection_and_nonempty_replacement() {
        let state = Rc::new(SpotAnswer::default()).reduce(SpotAction::Check { repair_required: true });
        assert!(!state.checked);
        let state = state.reduce(SpotAction::Select(1));
        let state = state.reduce(SpotAction::Edit("  ".to_owned())).reduce(SpotAction::Composition(false));
        assert!(!state.reduce(SpotAction::Check { repair_required: true }).checked);
    }

    #[test]
    fn composition_and_checked_answers_block_changes() {
        let state = Rc::new(SpotAnswer::default())
            .reduce(SpotAction::Select(1))
            .reduce(SpotAction::Edit("朋友".to_owned())).reduce(SpotAction::Composition(true));
        assert!(!state.clone().reduce(SpotAction::Check { repair_required: true }).checked);
        let state = state
            .reduce(SpotAction::Edit("朋友".to_owned())).reduce(SpotAction::Composition(false))
            .reduce(SpotAction::Check { repair_required: true });
        assert!(state.checked);
        let unchanged = state
            .clone()
            .reduce(SpotAction::Select(2))
            .reduce(SpotAction::Edit("wrong".to_owned())).reduce(SpotAction::Composition(false));
        assert_eq!(state.selected, unchanged.selected);
        assert_eq!(state.replacement, unchanged.replacement);
        assert_eq!(*unchanged.reduce(SpotAction::Reset), SpotAnswer::default());
    }
}
