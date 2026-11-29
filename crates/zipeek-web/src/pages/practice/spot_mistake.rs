use web_sys::HtmlInputElement;
use crate::pages::practice::feedback::ContinueExerciseKind;
use std::rc::Rc;

use super::feedback::{ExerciseReview, ExerciseSubmitAction, FeedbackVerdict};
use super::instruction::InstructionIcon;
use super::surface::ExerciseSurface;
use crate::services::practice_session_store::{ExerciseAssessment, ExerciseVerdict};
use yew::prelude::*;
use zipeek_exercises::spot_mistake::{self, MistakePrompt};

#[derive(Properties, PartialEq)]
pub struct SpotMistakeProps {
    pub seed: u64,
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
    Edit(String, bool),
    Check,
}

impl Reducible for SpotAnswer {
    type Action = SpotAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            SpotAction::Reset => next = Self::default(),
            SpotAction::Select(index) if !next.checked => next.selected = Some(index),
            SpotAction::Edit(value, composing) if !next.checked => {
                next.replacement = value;
                next.composing = composing;
            }
            SpotAction::Check
                if next.selected.is_some()
                    && !next.replacement.trim().is_empty()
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
    let prompt: &'static MistakePrompt =
        &spot_mistake::PROMPTS[props.seed as usize % spot_mistake::PROMPTS.len()];
    let answer = use_reducer(SpotAnswer::default);
    {
        let answer = answer.clone();
        use_effect_with(props.seed, move |_| answer.dispatch(SpotAction::Reset));
    }
    let verdict = spot_mistake::grade(prompt, answer.selected, &answer.replacement);
    let on_input = {
        let answer = answer.clone();
        Callback::from(move |event: InputEvent| {
            let field: HtmlInputElement = event.target_unchecked_into();
            answer.dispatch(SpotAction::Edit(field.value(), event.is_composing()));
        })
    };
    let on_keydown = Callback::from(move |event: KeyboardEvent| {
        if event.key() == "Enter" && (event.is_composing() || event.key_code() == 229) {
            event.prevent_default();
        }
    });
    let on_check = {
        let answer = answer.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            answer.dispatch(SpotAction::Check);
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
                    verdict: match (identified, repaired) {
                        (true, true) => ExerciseVerdict::Correct,
                        (false, false) => ExerciseVerdict::Incorrect,
                        _ => ExerciseVerdict::PartiallyCorrect,
                    },
                    attempts: 1,
                    mistakes: u16::from(!identified) + u16::from(!repaired),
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
            <ExerciseSurface icon={InstructionIcon::Find} instruction="Find the mistake and enter its correction">
            <p>{prompt.meaning}</p>
            <div class="flex flex-wrap gap-2" role="group" aria-label="Select the incorrect Chinese phrase" lang="zh-CN">
                {for prompt.spans.iter().enumerate().map(|(index, span)| {
                    let answer_for_click = answer.clone();
                    let choose = Callback::from(move |_: MouseEvent| answer_for_click.dispatch(SpotAction::Select(index)));
                    html! {
                        <button key={index.to_string()} type="button" onclick={choose}
                            disabled={answer.checked} aria-pressed={(answer.selected == Some(index)).to_string()}
                            class="rounded-lg border border-line bg-raised px-3 py-3 text-ink disabled:opacity-60">
                            {span.to_string()}
                        </button>
                    }
                })}
            </div>
            <form onsubmit={on_check} class="space-y-3">
                <label for="spot-mistake-repair" class="block font-medium">{"Replacement Chinese phrase"}</label>
                <input id="spot-mistake-repair" type="text" lang="zh-CN" autocomplete="off"
                    class="w-full rounded-lg border border-line bg-raised px-4 py-3 text-ink"
                    value={answer.replacement.clone()} oninput={on_input} onkeydown={on_keydown}
                    disabled={answer.checked} />
                {if !answer.checked { html! {
                    <ExerciseSubmitAction label="Check answer" kind={ContinueExerciseKind::SpotMistake}
                        disabled={answer.selected.is_none() || answer.replacement.trim().is_empty() || answer.composing} />
                }} else { Html::default() }}
            </form>
            {if answer.checked { html! {
                <ExerciseReview verdict={if verdict.identified && verdict.repaired { FeedbackVerdict::Correct } else if verdict.identified || verdict.repaired { FeedbackVerdict::Partial } else { FeedbackVerdict::Incorrect }} on_continue={on_continue} kind={ContinueExerciseKind::SpotMistake}>
                    <p>{if verdict.identified { "Mistake identified correctly" } else { "Mistake not identified" }}</p>
                    <p>{if verdict.repaired { "Correction accepted" } else { "Correction not accepted" }}</p>
                    <p lang="zh-CN">{spot_mistake::corrected_sentence(prompt, prompt.accepted_replacements[0]).unwrap_or_default()}</p>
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
        let state = Rc::new(SpotAnswer::default()).reduce(SpotAction::Check);
        assert!(!state.checked);
        let state = state.reduce(SpotAction::Select(1));
        let state = state.reduce(SpotAction::Edit("  ".to_owned(), false));
        assert!(!state.reduce(SpotAction::Check).checked);
    }

    #[test]
    fn composition_and_checked_answers_block_changes() {
        let state = Rc::new(SpotAnswer::default())
            .reduce(SpotAction::Select(1))
            .reduce(SpotAction::Edit("朋友".to_owned(), true));
        assert!(!state.clone().reduce(SpotAction::Check).checked);
        let state = state
            .reduce(SpotAction::Edit("朋友".to_owned(), false))
            .reduce(SpotAction::Check);
        assert!(state.checked);
        let unchanged = state
            .clone()
            .reduce(SpotAction::Select(2))
            .reduce(SpotAction::Edit("wrong".to_owned(), false));
        assert_eq!(state.selected, unchanged.selected);
        assert_eq!(state.replacement, unchanged.replacement);
        assert_eq!(*unchanged.reduce(SpotAction::Reset), SpotAnswer::default());
    }
}
