use super::state::{Navigation, PickerAction, PickerState};
use crate::platform::browser::use_browser_document;
use crate::practice::grammar_selection::GrammarSelection;
use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, HtmlInputElement, Node};
use yew::prelude::*;

#[hook]
pub fn use_picker_interaction(root: NodeRef, state: UseReducerHandle<PickerState>, compact: bool) {
    let cap_document = use_browser_document();
    {
        let document = cap_document.clone();
        let root = root.clone();
        let state = state.clone();
        use_effect_with(state.open, move |visible| {
            let listener = if *visible {
                Some(EventListener::new(&document, "pointerdown", move |event| {
                    let inside = root
                        .cast::<Element>()
                        .zip(
                            event
                                .target()
                                .and_then(|target| target.dyn_into::<Node>().ok()),
                        )
                        .is_some_and(|(element, target)| element.contains(Some(&target)));
                    if !inside {
                        state.dispatch(PickerAction::Close);
                    }
                }))
            } else {
                None
            };
            move || drop(listener)
        });
    }
    {
        let root = root.clone();
        use_effect_with((compact, state.open), move |(compact, visible)| {
            if *compact && *visible {
                focus_search(&root);
            }
        });
    }
}

pub fn keyboard_handler(
    state: UseReducerHandle<PickerState>,
    search_trigger: NodeRef,
    change: Callback<GrammarSelection>,
    selected: GrammarSelection,
    navigate: Callback<Navigation>,
    highlighted: Option<u16>,
) -> Callback<KeyboardEvent> {
    Callback::from(move |event: KeyboardEvent| {
        if event.is_composing() {
            return;
        }
        match event.key().as_str() {
            "Escape" => {
                event.prevent_default();
                state.dispatch(PickerAction::Close);
                if let Some(trigger) = search_trigger.cast::<HtmlElement>() {
                    if let Err(error) = trigger.focus() {
                        log::warn!("Cannot restore grammar search focus: {error:?}");
                    }
                }
            }
            "Tab" => state.dispatch(PickerAction::Close),
            "ArrowDown" => {
                event.prevent_default();
                navigate.emit(Navigation::Next);
            }
            "ArrowUp" => {
                event.prevent_default();
                navigate.emit(Navigation::Previous);
            }
            "Enter" if state.open => {
                event.prevent_default();
                if let Some(id) = highlighted {
                    change.emit(selected.toggle(id));
                }
            }
            _ => {}
        }
    })
}

pub fn focus_search(root: &NodeRef) {
    let Some(element) = root.cast::<Element>() else {
        return;
    };
    match element.query_selector("[data-transformation-pattern-search]") {
        Ok(Some(input)) => {
            if let Err(error) = input.unchecked_into::<HtmlInputElement>().focus() {
                log::warn!("Cannot focus grammar search: {error:?}");
            }
        }
        Ok(None) => log::warn!("Grammar search input is unavailable"),
        Err(error) => log::warn!("Cannot locate grammar search input: {error:?}"),
    }
}
