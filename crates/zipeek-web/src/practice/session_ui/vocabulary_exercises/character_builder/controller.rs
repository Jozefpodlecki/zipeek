use super::drag::use_pointer_drag;
use crate::platform::browser::use_browser_document;
use zipeek_pedagogy::learning::LearningItem;

use super::super::{character::builder_bank, progress::VocabularyRoundResult};
use super::{
    CharacterBuilderProps,
    drag::PointerDrag,
    reducer::BuilderAction,
    state::{BuilderPhase, BuilderState},
    timing::ClickSuppression,
};
use crate::platform::performance_clock::use_performance_clock;
use zipeek_application::practice::AnswerPolicy;
use zipeek_pedagogy::learning::assessment::AssessmentCapability;
use zipeek_pedagogy::learning::assessment::AssessmentEvidence;
use zipeek_pedagogy::learning::assessment::ExerciseVerdict;
use gloo::timers::callback::Timeout;
use std::{cell::RefCell, rc::Rc};
use yew::prelude::*;

pub struct BuilderController {
    pub state: UseReducerHandle<BuilderState>,
    pub bank: Vec<char>,
    pub dragged_tile: UseStateHandle<Option<usize>>,
    pub pointer_drag: Rc<RefCell<Option<PointerDrag>>>,
    pub suppress_click: Rc<RefCell<ClickSuppression>>,
    pub on_check: Callback<MouseEvent>,
    pub on_drop_tile: Callback<DragEvent>,
    pub on_drop_bank: Callback<DragEvent>,
    pub on_drag_over: Callback<DragEvent>,
    pub on_continue: Callback<MouseEvent>,
    pub on_add_character: Callback<usize>,
    pub on_start_character_drag: Callback<usize>,
    pub on_end_character_drag: Callback<()>,
    pub on_start_character_pointer: Callback<(usize, i32, i32)>,
}

#[hook]
pub fn use_builder(props: &CharacterBuilderProps) -> BuilderController {
    let state = use_reducer(BuilderState::default);
    let cap_document = use_browser_document();
    let dragged_tile = use_state(|| None::<usize>);
    let pointer_drag = use_mut_ref(|| None::<PointerDrag>);
    let suppress_click = use_mut_ref(ClickSuppression::default);
    let clock = use_performance_clock();
    let bank = builder_bank(&props.word, &props.words, props.seed);

    {
        let state = state.clone();
        let on_review_change = props.on_review_change.clone();
        let ready = matches!(
            state.phase,
            BuilderPhase::Reviewed { correct: true } | BuilderPhase::Leaving { correct: true }
        );
        use_effect_with(ready, move |ready| {
            on_review_change.emit(*ready);
        });
    }
    let capacity = props.word.simplified.chars().count();
    let retry = props.options.answer_policy == AnswerPolicy::RetryUntilCorrect;
    let pending_advance = use_mut_ref(|| None::<Timeout>);
    {
        let state = state.clone();
        let dragged_tile = dragged_tile.clone();
        let pointer_drag = pointer_drag.clone();
        let pending_advance = pending_advance.clone();
        let suppress_click = suppress_click.clone();
        use_effect_with((props.word.id, props.seed, props.options), move |_| {
            suppress_click.borrow_mut().clear();
            pending_advance.borrow_mut().take();
            pointer_drag.borrow_mut().take();
            dragged_tile.set(None);
            state.dispatch(BuilderAction::Reset);
        });
    }
    {
        let pending_advance = pending_advance.clone();
        use_effect_with((), move |_| {
            move || {
                pending_advance.borrow_mut().take();
            }
        });
    }
    {
        let state = state.clone();
        let bank = bank.clone();
        let expected = props.word.simplified.clone();
        use_effect_with(
            (
                state.selection.clone(),
                props.options.automatic_check,
                state.phase,
                props.word.id,
                props.seed,
            ),
            move |(_, automatic, _, _, _)| {
                if *automatic && state.editable() && state.selection.len() == capacity {
                    state.dispatch(BuilderAction::Submit {
                        bank,
                        expected,
                        retry,
                        automatic: true,
                    });
                }
                || ()
            },
        );
    }
    {
        let state = state.clone();
        use_effect_with(
            (state.phase, props.word.id, props.seed),
            move |(phase, _, _)| {
                let timer = (*phase == BuilderPhase::RetryDelay)
                    .then(|| Timeout::new(500, move || state.dispatch(BuilderAction::Retry)));
                move || drop(timer)
            },
        );
    }
    let on_check = {
        let state = state.clone();
        let bank = bank.clone();
        let expected = props.word.simplified.clone();
        Callback::from(move |_| {
            state.dispatch(BuilderAction::Submit {
                bank: bank.clone(),
                expected: expected.clone(),
                retry,
                automatic: false,
            });
        })
    };
    use_pointer_drag(
        &cap_document,
        &state,
        &pointer_drag,
        &suppress_click,
        &clock,
        bank.len(),
        capacity,
    );
    let on_drop_tile = {
        let state = state.clone();
        let dragged_tile = dragged_tile.clone();
        let bank_len = bank.len();
        Callback::from(move |event: DragEvent| {
            event.prevent_default();
            if let Some(tile) = *dragged_tile {
                if state.editable() {
                    state.dispatch(BuilderAction::Add {
                        tile,
                        available: bank_len,
                        capacity,
                    });
                }
                dragged_tile.set(None);
            }
        })
    };
    let on_drop_bank = {
        let state = state.clone();
        let dragged_tile = dragged_tile.clone();
        Callback::from(move |event: DragEvent| {
            event.prevent_default();
            if state.editable()
                && let Some(tile) = *dragged_tile
                && let Some(slot) = state
                    .selection
                    .iter()
                    .position(|selected| *selected == tile)
            {
                state.dispatch(BuilderAction::Remove(slot));
            }
            dragged_tile.set(None);
        })
    };
    let on_drag_over = Callback::from(|event: DragEvent| event.prevent_default());
    let on_continue = {
        let state = state.clone();
        let on_completed = props.on_completed.clone();
        let pending_advance = pending_advance.clone();
        let target = props.word.simplified.clone();
        let learning_item = LearningItem::Vocabulary(props.word.id.as_i32());
        Callback::from(move |_| {
            if !matches!(state.phase, BuilderPhase::Reviewed { .. }) {
                return;
            }
            state.dispatch(BuilderAction::Continue);
            let on_completed = on_completed.clone();
            let result = match state.phase {
                BuilderPhase::Reviewed { correct } => VocabularyRoundResult {
                    correct,
                    attempts: state.attempts,
                    mistakes: state.mistakes,
                    item_evidence: vec![AssessmentEvidence {
                        item: Some(learning_item.clone()),
                        recognition_validated: false,
                        capability: AssessmentCapability::CharacterSequenceConstruction,
                        target: target.clone(),
                        verdict: if !correct {
                            ExerciseVerdict::Incorrect
                        } else if state.mistakes == 0 {
                            ExerciseVerdict::Correct
                        } else {
                            ExerciseVerdict::PartiallyCorrect
                        },
                        attempts: state.attempts.clamp(1, u16::MAX as u32) as u16,
                        mistakes: state.mistakes.min(u16::MAX as u32) as u16,
                        hints: 0,
                        assisted: false,
                    }],
                },
                _ => return,
            };
            *pending_advance.borrow_mut() = Some(Timeout::new(180, move || {
                on_completed.emit(result);
            }));
        })
    };

    let on_add_character = {
        let state = state.clone();
        let suppress_click = suppress_click.clone();
        let clock = clock.clone();
        let available = bank.len();
        Callback::from(move |tile: usize| {
            if suppress_click.borrow().is_active(&clock) {
                return;
            }
            state.dispatch(BuilderAction::Add {
                tile,
                available,
                capacity,
            });
        })
    };
    let on_start_character_drag = {
        let dragged_tile = dragged_tile.clone();
        Callback::from(move |tile: usize| dragged_tile.set(Some(tile)))
    };
    let on_end_character_drag = {
        let dragged_tile = dragged_tile.clone();
        Callback::from(move |(): ()| dragged_tile.set(None))
    };
    let on_start_character_pointer = {
        let pointer_drag = pointer_drag.clone();
        Callback::from(move |(tile, x, y): (usize, i32, i32)| {
            *pointer_drag.borrow_mut() = Some(PointerDrag {
                tile,
                start_x: x,
                start_y: y,
                was_placed: false,
            });
        })
    };
    BuilderController {
        state,
        bank,
        dragged_tile,
        pointer_drag,
        suppress_click,
        on_check,
        on_drop_tile,
        on_drop_bank,
        on_drag_over,
        on_continue,
        on_add_character,
        on_start_character_drag,
        on_end_character_drag,
        on_start_character_pointer,
    }
}
