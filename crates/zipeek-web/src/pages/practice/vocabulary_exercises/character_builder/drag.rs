use super::{
    reducer::BuilderAction,
    state::{BuilderPhase, BuilderState},
};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{Document, PointerEvent};
use yew::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PointerDrag {
    pub tile: usize,
    pub start_x: i32,
    pub start_y: i32,
    pub was_placed: bool,
}

impl PointerDrag {
    pub fn moved_to(self, x: i32, y: i32) -> bool {
        (i64::from(x) - i64::from(self.start_x)).abs()
            + (i64::from(y) - i64::from(self.start_y)).abs() >= 12
    }
}

#[hook]
pub(super) fn use_pointer_drag(
    document: &Document,
    state: &UseReducerHandle<BuilderState>,
    pointer_drag: &Rc<RefCell<Option<PointerDrag>>>,
    suppress_click: &Rc<RefCell<f64>>,
    available: usize,
    capacity: usize,
) {
    {
        let state = state.clone();
        let pointer_drag = pointer_drag.clone();
        let suppress_click = suppress_click.clone();
        use_effect_with(
            (
                state.selection.clone(),
                state.phase,
                capacity,
                document.clone(),
            ),
            move |(_, phase, capacity, document)| {
                let blocked = *phase != BuilderPhase::Editing;
                let capacity = *capacity;
                let listeners = {
                    let target_document = document.clone();
                    let pointer_drag_for_up = pointer_drag.clone();
                    let suppress_click = suppress_click.clone();
                    let up =
                        gloo::events::EventListener::new(document, "pointerup", move |event| {
                            let Some(drag) = pointer_drag_for_up.borrow_mut().take() else {
                                return;
                            };
                            let Some(event) = event.dyn_ref::<PointerEvent>() else {
                                return;
                            };
                            if !drag.moved_to(event.client_x(), event.client_y()) {
                                return;
                            }
                            let Some(target) = target_document.element_from_point(
                                event.client_x() as f32,
                                event.client_y() as f32,
                            ) else {
                                return;
                            };
                            if blocked {
                                return;
                            }
                            if let Ok(Some(slot)) = target.closest("[data-character-slot]") {
                                if let Some(position) = slot
                                    .get_attribute("data-character-slot")
                                    .and_then(|slot| slot.parse::<usize>().ok())
                                {
                                    let next = super::super::character::place_tile(
                                        &state.selection,
                                        drag.tile,
                                        available,
                                        capacity,
                                        position,
                                    );
                                    if next != state.selection {
                                        state.dispatch(BuilderAction::Place {
                                            tile: drag.tile,
                                            available,
                                            capacity,
                                            slot: position,
                                        });
                                        *suppress_click.borrow_mut() = js_sys::Date::now() + 350.0;
                                    }
                                }
                            } else if drag.was_placed
                                && target
                                    .closest("[data-character-bank]")
                                    .ok()
                                    .flatten()
                                    .is_some()
                            {
                                if let Some(index) = state
                                    .selection
                                    .iter()
                                    .position(|selected| *selected == drag.tile)
                                {
                                    state.dispatch(BuilderAction::Remove(index));
                                    *suppress_click.borrow_mut() = js_sys::Date::now() + 350.0;
                                }
                            }
                        });
                    let pointer_drag = pointer_drag.clone();
                    let cancel =
                        gloo::events::EventListener::new(document, "pointercancel", move |_| {
                            pointer_drag.borrow_mut().take();
                        });
                    (up, cancel)
                };
                move || drop(listeners)
            },
        );
    }
}
