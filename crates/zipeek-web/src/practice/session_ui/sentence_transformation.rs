use crate::settings::use_preferences_service;
use std::ops::Deref;
use web_sys::HtmlTextAreaElement;
use yew::{Reducible, TargetCast};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::input::TextArea;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;

use zipeek_plugin_web::practice::feedback::*;
use zipeek_plugin_web::practice::instruction::InstructionIcon;
use zipeek_plugin_web::practice::review_slot::*;
use super::sentence_presentation::*;
use zipeek_plugin_web::practice::surface::ExerciseSurface;
use zipeek_plugin_web::practice::feedback::ContinueExerciseKind;
use crate::translation::*;
use std::rc::Rc;
use yew::prelude::*;
use zipeek_exercises::sentence_transformation::{
    self, AnswerMode, GeneratedTransformation, TransformationAction, TransformationState,
};

use zipeek_application::practice::SentenceTransformationOptions;
use zipeek_pedagogy::learning::assessment::ExerciseAssessment;

#[derive(Properties, PartialEq)]
pub struct SentenceTransformationProps {
    pub seed: u64,
    pub item: GeneratedTransformation,
    pub options: SentenceTransformationOptions,
    pub on_completed: Callback<()>,
    #[prop_or_default]
    pub on_assessed: Option<Callback<ExerciseAssessment>>,
}

#[function_component(SentenceTransformation)]
pub fn sentence_transformation(props: &SentenceTransformationProps) -> Html {
    html! { <TransformationExercise key={format!("{}-{:?}", props.seed, props.options.answer_mode)}
    item={Rc::new(props.item.clone())} seed={props.seed} mode={props.options.answer_mode} show_pinyin={props.options.show_pinyin} on_completed={props.on_completed.clone()} on_assessed={props.on_assessed.clone()} /> }
}

#[derive(Properties, PartialEq)]
struct TransformationExerciseProps {
    item: Rc<GeneratedTransformation>,
    seed: u64,
    mode: AnswerMode,
    show_pinyin: bool,
    on_completed: Callback<()>,
    #[prop_or_default]
    on_assessed: Option<Callback<ExerciseAssessment>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TransformationUiState(TransformationState);

impl Deref for TransformationUiState {
    type Target = TransformationState;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for TransformationUiState {
    type Action = (
        TransformationAction,
        Rc<GeneratedTransformation>,
        AnswerMode,
    );
    fn reduce(self: Rc<Self>, (action, item, mode): Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        if item.with_item(|item| next.0.apply(item, mode, action)) {
            Rc::new(next)
        } else {
            self
        }
    }
}

#[function_component(TransformationExercise)]
fn transformation_exercise(props: &TransformationExerciseProps) -> Html {
    let item = &props.item;
    let typography = use_preferences_service().exercise_typography();
    let mode = props.mode;
    let state = use_reducer(|| TransformationUiState(TransformationState::new(mode)));
    let selected = &state.selected;
    let typed = &state.typed;
    let checked = state.checked;
    let use_tiles = state.use_tiles;
    let order = item.with_item(|item| sentence_transformation::shuffled_ids(item, props.seed));
    let correct = item.with_item(|item| state.is_correct(item));
    let add_tile = {
        let state = state.clone();
        let item = Rc::clone(item);
        Callback::from(move |id: usize| {
            state.dispatch((TransformationAction::AddTile(id), Rc::clone(&item), mode))
        })
    };
    let remove_tile = {
        let state = state.clone();
        let item = Rc::clone(item);
        Callback::from(move |id: usize| {
            if let Some(position) = state.selected.iter().position(|&tile| tile == id) {
                state.dispatch((
                    TransformationAction::RemoveTile(position),
                    Rc::clone(&item),
                    mode,
                ));
            }
        })
    };
    let reorder = {
        let state = state.clone();
        let item = Rc::clone(item);
        Callback::from(move |(tile, target)| {
            state.dispatch((
                TransformationAction::MoveBefore { tile, target },
                Rc::clone(&item),
                mode,
            ))
        })
    };
    let move_to_end = {
        let state = state.clone();
        let item = Rc::clone(item);
        Callback::from(move |tile| {
            state.dispatch((
                TransformationAction::MoveToEnd(tile),
                Rc::clone(&item),
                mode,
            ))
        })
    };
    let undo = {
        let state = state.clone();
        let item = Rc::clone(item);
        Callback::from(move |_: MouseEvent| {
            state.dispatch((TransformationAction::Undo, Rc::clone(&item), mode))
        })
    };
    let clear = {
        let state = state.clone();
        let item = Rc::clone(item);
        Callback::from(move |_: MouseEvent| {
            state.dispatch((TransformationAction::ResetTiles, Rc::clone(&item), mode))
        })
    };
    let update_typed = {
        let state = state.clone();
        let item = Rc::clone(item);
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<HtmlTextAreaElement>() {
                state.dispatch((
                    TransformationAction::SetTyped(input.value()),
                    Rc::clone(&item),
                    mode,
                ));
            }
        })
    };
    let check = {
        let state = state.clone();
        let item = Rc::clone(item);
        Callback::from(move |_: MouseEvent| {
            state.dispatch((TransformationAction::Check, Rc::clone(&item), mode))
        })
    };
    let use_tiles_mode = {
        let state = state.clone();
        let item = Rc::clone(item);
        Callback::from(move |_: MouseEvent| {
            state.dispatch((TransformationAction::UseTiles(true), Rc::clone(&item), mode))
        })
    };
    let use_typing_mode = {
        let state = state.clone();
        let item = Rc::clone(item);
        Callback::from(move |_: MouseEvent| {
            state.dispatch((
                TransformationAction::UseTiles(false),
                Rc::clone(&item),
                mode,
            ))
        })
    };
    let continue_session = {
        let on_completed = props.on_completed.clone();
        let on_assessed = props.on_assessed.clone();
        let assessment = item.with_item(|item| state.completed_assessment(item));
        Callback::from(move |_: MouseEvent| {
            if let Some(assessment) = &assessment {
                if let Some(on_assessed) = &on_assessed {
                    on_assessed.emit(assessment.clone());
                } else {
                    on_completed.emit(());
                }
            }
        })
    };
    let can_check = item.with_item(|item| state.can_check(item));

    html! {
        <div
            class="w-full"
            data-practice-sentence-transformation=""
            data-item-id="generated-transformation"
            data-transformation-pattern={item.target_structure.clone()}
            data-transformation-method={if use_tiles {"tiles"} else {"typing"}}
            data-transformation-status={if checked {if correct {"correct"} else {"incorrect"}} else {"editing"}}
        >
            <ExerciseSurface
                icon={InstructionIcon::Exercise("sentence-transformation")}
                instruction="Rewrite using the requested grammar pattern"
            >
            <SentencePrompt source={item.original.clone()} source_is_chinese=true pinyin={if props.show_pinyin { item.original_pinyin.clone() } else { String::new() }} />
            <div class="space-y-2 rounded-xl border border-line bg-raised/50 p-3 text-center">
                <p class={Typography::Caption.class()}>{"Target construction"}</p>
                <p class="text-lg font-semibold text-ink">{&item.target_structure}</p>
                <p class="text-sm">{&item.instruction}</p>
            </div>
            {if mode == AnswerMode::Both { html! {
                <div
                    role="group"
                    aria-label="Answer method"
                    data-transformation-method-switch=""
                    class={FlowStyle::WrappingRow.class()}
                >
                    <Button
                        on_click={use_tiles_mode}
                        disabled={checked}
                        pressed={use_tiles.to_string()}
                        class={classes!("rounded-lg", "px-4", "py-2", if use_tiles {"bg-brand-action text-white"} else {"border border-line bg-raised"})}
                        data={DataAttributes::default().with("data-transformation-select-method", "tiles")}
                    >
                        {"Word tiles"}
                    </Button>
                    <Button
                        on_click={use_typing_mode}
                        disabled={checked}
                        pressed={(!use_tiles).to_string()}
                        class={classes!("rounded-lg", "px-4", "py-2", if !use_tiles {"bg-brand-action text-white"} else {"border border-line bg-raised"})}
                        data={DataAttributes::default().with("data-transformation-select-method", "typing")}
                    >
                        {"Type answer"}
                    </Button>
                </div>
            }} else {Html::default()}}
            {if use_tiles { html! { <>
                <SentenceWordBank words={item.bank.clone()} target_language="zh"
                    pinyin={if props.show_pinyin { item.bank_pinyin.clone() } else { Vec::new() }}
                    transformation=true exercise_sizing=true order={order} selected={selected.clone()} disabled={checked}
                    presentation={WordBankPresentation::Compact} on_add={add_tile} on_remove={remove_tile} on_reorder={reorder} on_move_to_end={move_to_end} />
            </> }} else {html! {
                <div class="space-y-2">
                    <label
                        for="transformation-typed-answer"
                        class="block text-sm font-semibold"
                    >{"Your Chinese sentence"}</label>
                    <TextArea
                        id="transformation-typed-answer"
                        lang="zh-CN"
                        rows="3"
                        value={typed.to_owned()}
                        on_input={update_typed}
                        disabled={checked}
                        placeholder="Type the complete Chinese sentence"
                        class={classes!("w-full", "rounded-lg", "border", "border-line", "bg-raised", "p-3", "disabled:opacity-70", typography.tile())}
                        data={DataAttributes::default().with("data-transformation-typed-answer", "")}
                    />
                    <p class={Typography::Caption.class()}>{"Spaces and final punctuation are optional. Other variations must match a generated accepted answer."}</p>
                </div>
            }}}
            <ExerciseReviewSlot
                phase={ReviewPhase::from_reviewed(checked)}
                actions={html! { <SentenceActions kind={SentenceActionKind::Transformation} undo={use_tiles.then_some(undo)} reset={use_tiles.then_some(clear)} check={Some(check)}
                    has_selection={!selected.is_empty()} can_check={can_check} /> }}
            >
                if checked {
                    <ExerciseReview reserved=true theme_neutral=true verdict={if correct { FeedbackVerdict::Correct } else { FeedbackVerdict::Incorrect }} on_continue={continue_session} kind={ContinueExerciseKind::SentenceTransformation}>
                        <span data-transformation-feedback={if correct {"correct"} else {"incorrect"}} />
                        <p class="text-sm">{if correct {&item.explanation} else {&item.incorrect_feedback}}</p>
                        <p><strong>{"Accepted answer: "}</strong><span lang="zh-CN">{item.with_item(|view| sentence_transformation::answer(view, &item.accepted_orders[0])).unwrap_or_default()}</span></p>
                    </ExerciseReview>
                }
            </ExerciseReviewSlot>
            </ExerciseSurface>
        </div>
    }
}
