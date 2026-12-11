use crate::practice::session_ui::review_slot::{ExerciseReviewSlot, ReviewPhase};
use zipeek_ui::typography::Typography;
use zipeek_ui::button::IconButton;
use crate::practice::session_ui::feedback::ContinueExerciseKind;
use crate::practice::session_ui::sentence_presentation::SentenceActionKind;
use crate::practice::session_ui::sentence_presentation::SentenceActions;
use crate::practice::session_ui::sentence_presentation::SentencePrompt as SharedSentencePrompt;
use std::{ops::Deref, rc::Rc};
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_exercises::sentence_builder::{
    self, BuilderAction, BuilderState, SentencePrompt, TileId, Verdict,
};

use zipeek_exercises::sentence_builder::SentenceBuilderOptions;
use zipeek_pedagogy::learning::assessment::ExerciseAssessment;
use crate::practice::session_ui::feedback::ExerciseFeedback;
use crate::practice::session_ui::feedback::ExerciseReview;
use crate::practice::session_ui::feedback::FeedbackVerdict;
use crate::practice::session_ui::instruction::InstructionIcon;
use crate::practice::session_ui::surface::ExerciseSurface;
use crate::translation::SentenceWordBank;
use crate::translation::WordBankPresentation;
use zipeek_core::sentence_tiles::TileMove;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub seed: u64,
    pub prompt: &'static SentencePrompt,
    pub options: SentenceBuilderOptions,
    pub on_completed: Callback<()>,
    #[prop_or_default]
    pub on_assessed: Option<Callback<ExerciseAssessment>>,
}

#[derive(PartialEq)]
struct ReducerState(BuilderState);

impl Deref for ReducerState {
    type Target = BuilderState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for ReducerState {
    type Action = BuilderAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = self.0.clone();
        next.apply(action);
        if next == self.0 {
            self
        } else {
            Rc::new(Self(next))
        }
    }
}

#[function_component(SentenceBuilderExercise)]
pub fn sentence_builder_exercise(props: &Props) -> Html {
    let prompt = props.prompt;
    let state = use_reducer_eq(|| {
        ReducerState(BuilderState::new(
            prompt,
            props.options.automatic_check,
            props.options.retry_incorrect,
        ))
    });
    let bank = use_memo(props.seed, move |seed| {
        sentence_builder::shuffled_tile_ids(prompt, *seed)
    });
    {
        let on_completed = props.on_completed.clone();
        let on_assessed = props.on_assessed.clone();
        let result = state.completed_assessment();
        use_effect_with(result, move |result| {
            if let Some(assessment) = result {
                if let Some(on_assessed) = &on_assessed {
                    on_assessed.emit(assessment.clone());
                } else {
                    on_completed.emit(());
                }
            }
        });
    }
    let on_action = {
        let state = state.clone();
        Callback::from(move |action| state.dispatch(action))
    };
    let undo = {
        let on_action = on_action.clone();
        Callback::from(move |_: MouseEvent| on_action.emit(BuilderAction::Undo))
    };
    let clear = {
        let on_action = on_action.clone();
        Callback::from(move |_: MouseEvent| on_action.emit(BuilderAction::Clear))
    };
    let check = {
        let on_action = on_action.clone();
        Callback::from(move |_: MouseEvent| on_action.emit(BuilderAction::Check))
    };
    let retry = {
        let on_action = on_action.clone();
        Callback::from(move |_: MouseEvent| on_action.emit(BuilderAction::Retry))
    };
    let continue_session = {
        let on_action = on_action.clone();
        Callback::from(move |_: MouseEvent| on_action.emit(BuilderAction::Continue))
    };
    let add_tile = {
        let on_action = on_action.clone();
        Callback::from(move |index| on_action.emit(BuilderAction::Choose(TileId::new(index))))
    };
    let remove_tile = {
        let on_action = on_action.clone();
        Callback::from(move |index| on_action.emit(BuilderAction::Remove(TileId::new(index))))
    };
    let reorder = {
        let on_action = on_action.clone();
        Callback::from(move |(tile, target)| {
            on_action.emit(BuilderAction::Place(TileMove::Before { tile, target }))
        })
    };
    let move_to_end = {
        let on_action = on_action.clone();
        Callback::from(move |tile| on_action.emit(BuilderAction::Place(TileMove::End(tile))))
    };
    let selected = state
        .selected()
        .iter()
        .map(|tile| tile.index())
        .collect::<Vec<_>>();
    let locked = state.locked();
    let stimulus = html! {
        <div data-sentence-builder-prompt="">
            <SharedSentencePrompt source={prompt.meaning.to_owned()} source_is_chinese=false />
        </div>
    };
    html! {
        <div class="w-full" data-practice-sentence-builder="" data-auto-check={props.options.automatic_check.to_string()} data-retry-incorrect={props.options.retry_incorrect.to_string()}>
            <ExerciseSurface icon={InstructionIcon::Exercise("sentence-builder")} instruction="Arrange the tiles to build the sentence" {stimulus}>
            <SentenceWordBank words={prompt.tiles.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>()}
                target_language="zh" exercise_sizing=true presentation={WordBankPresentation::Builder}
                order={(*bank).clone()} selected={selected.clone()} answer_slots={props.options.show_slots.then_some(prompt.tiles.len())} disabled={locked}
                on_add={add_tile} on_remove={remove_tile} on_reorder={reorder} on_move_to_end={move_to_end} />
            <ExerciseReviewSlot phase={ReviewPhase::from_reviewed(state.verdict().is_some())}
                actions={if !locked { html! { <SentenceActions kind={SentenceActionKind::Builder} undo={Some(undo)} reset={Some(clear)} check={(!props.options.automatic_check).then_some(check)} has_selection={!selected.is_empty()} can_check={state.complete_order()} /> } } else { Html::default() }}>
                if let Some(verdict) = state.verdict() {
                    if verdict == Verdict::Incorrect && props.options.retry_incorrect {
                        <ExerciseFeedback reserved=true verdict={FeedbackVerdict::Incorrect}>
                            <p class="min-h-0 flex-1 overflow-y-auto text-sm text-ink" data-exercise-review-body="">{"Try another order"}</p>
                            <div class="flex shrink-0 justify-end" data-exercise-review-actions="">
                                <IconButton on_click={retry} title="Try again" label="Try again" class="inline-flex size-11 items-center justify-center rounded-lg border border-line text-ink hover:bg-surface" icon={IconData::LUCIDE_ROTATE_CCW} width="20" height="20" />
                            </div>
                        </ExerciseFeedback>
                    } else {
                        <ExerciseReview reserved=true
                            verdict={if verdict == Verdict::Correct { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }}
                            on_continue={continue_session}
                            disabled={!state.can_continue()}
                            kind={ContinueExerciseKind::SentenceBuilder}
                        >
                            if verdict == Verdict::Incorrect {
                                if let Some(solution) = prompt.accepted_orders.first().and_then(|order| sentence_builder::sentence(prompt, order)) {
                                    <p lang="zh-CN">{solution}</p>
                                }
                            }
                            <p class={Typography::BodyMuted.class()}>{prompt.explanation}</p>
                        </ExerciseReview>
                    }
                }
            </ExerciseReviewSlot>
            </ExerciseSurface>
        </div>
    }
}
