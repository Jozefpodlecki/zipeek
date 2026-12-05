use wasm_bindgen::JsCast;
use web_sys::{CompositionEvent, HtmlInputElement, InputEvent, KeyboardEvent};
use yew::prelude::*;
use zipeek_core::{PinyinTone, format_pinyin_syllable, pinyin_candidates};

use super::editing::{self, Edit};
use super::state::{PickerAction, PickerState};
use super::suggestion_list::SuggestionList;

#[derive(Properties, PartialEq)]
pub struct PinyinInputProps {
    pub id: AttrValue,
    pub aria_label: AttrValue,
    pub value: String,
    pub on_change: Callback<String>,
    #[prop_or_default]
    pub on_commit: Option<Callback<String>>,
    #[prop_or_default]
    pub placeholder: AttrValue,
    #[prop_or_default]
    pub disabled: bool,
}

fn caret(input: &HtmlInputElement) -> u32 {
    input
        .selection_start()
        .ok()
        .flatten()
        .unwrap_or_else(|| input.value().encode_utf16().count() as u32)
}

fn apply_edit(input: &HtmlInputElement, edit: &Edit) {
    if input.value() != edit.value {
        input.set_value(&edit.value);
        if let Err(error) = input.set_selection_range(edit.caret, edit.caret) {
            web_sys::console::warn_1(&error);
        }
    }
}

#[function_component(PinyinInput)]
pub fn pinyin_input(props: &PinyinInputProps) -> Html {
    let state = use_reducer(PickerState::default);
    let input_ref = use_node_ref();
    let composing = use_mut_ref(|| false);
    let range = editing::syllable_range(&props.value, state.caret);
    let candidates: Vec<String> =
        if state.focused && !state.composing && !state.dismissed && !props.disabled {
            pinyin_candidates(&props.value[range.clone()], 3)
                .into_iter()
                .flat_map(|base| {
                    PinyinTone::ALL
                        .into_iter()
                        .filter_map(move |tone| format_pinyin_syllable(&base, tone))
                })
                .collect()
        } else {
            Vec::new()
        };
    let list_id = format!("{}-suggestions", props.id);
    let active = state.active.filter(|index| *index < candidates.len());
    let active_id = active.map(|index| format!("{list_id}-{index}"));

    let publish = {
        let state = state.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |edit: Edit| {
            state.dispatch(PickerAction::Edit(edit.caret));
            on_change.emit(edit.value);
        })
    };
    let on_input = {
        let composing = composing.clone();
        let publish = publish.clone();
        Callback::from(move |event: InputEvent| {
            if event.is_composing() || *composing.borrow() {
                return;
            }
            if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                let edit = editing::numbered(&input.value(), caret(&input));
                apply_edit(&input, &edit);
                publish.emit(edit);
            }
        })
    };
    let latest_publish = use_mut_ref(|| publish.clone());
    *latest_publish.borrow_mut() = publish.clone();
    {
        let input_ref = input_ref.clone();
        let composing = composing.clone();
        let state = state.clone();
        let latest_publish = latest_publish.clone();
        use_effect_with((), move |_| {
            let listeners = input_ref.cast::<HtmlInputElement>().map(|input| {
                let start_state = state.clone();
                let start_composing = composing.clone();
                let start =
                    gloo::events::EventListener::new(&input, "compositionstart", move |_| {
                        *start_composing.borrow_mut() = true;
                        start_state.dispatch(PickerAction::Composition(true));
                    });
                let end_input = input.clone();
                let end =
                    gloo::events::EventListener::new(&input, "compositionend", move |event| {
                        if event.dyn_ref::<CompositionEvent>().is_none() {
                            return;
                        }
                        *composing.borrow_mut() = false;
                        state.dispatch(PickerAction::Composition(false));
                        let edit = editing::numbered(&end_input.value(), caret(&end_input));
                        apply_edit(&end_input, &edit);
                        let publish = latest_publish.borrow().clone();
                        publish.emit(edit);
                    });
                (start, end)
            });
            move || drop(listeners)
        });
    }
    {
        let composing = composing.clone();
        let state = state.clone();
        use_effect_with(props.disabled, move |disabled| {
            if *disabled {
                *composing.borrow_mut() = false;
                state.dispatch(PickerAction::Composition(false));
                state.dispatch(PickerAction::Blur);
            }
        });
    }
    let on_choose = {
        let state = state.clone();
        let candidates = candidates.clone();
        let input_ref = input_ref.clone();
        let publish = publish.clone();
        Callback::from(move |index: usize| {
            let Some(candidate) = candidates.get(index) else {
                return;
            };
            let Some(input) = input_ref.cast::<HtmlInputElement>() else {
                return;
            };
            let value = input.value();
            let edit = editing::replace(
                &value,
                editing::syllable_range(&value, caret(&input)),
                candidate,
            );
            apply_edit(&input, &edit);
            publish.emit(edit);
            state.dispatch(PickerAction::Dismiss);
            if let Err(error) = input.focus() {
                web_sys::console::warn_1(&error);
            }
        })
    };
    let on_keydown = {
        let state = state.clone();
        let composing = composing.clone();
        let on_choose = on_choose.clone();
        let on_commit = props.on_commit.clone();
        let count = candidates.len();
        Callback::from(move |event: KeyboardEvent| {
            if event.is_composing() || event.key_code() == 229 || *composing.borrow() {
                return;
            }
            match event.key().as_str() {
                "Escape" if count > 0 => {
                    event.prevent_default();
                    event.stop_propagation();
                    state.dispatch(PickerAction::Dismiss);
                }
                "ArrowDown" | "ArrowUp" if count > 0 => {
                    event.prevent_default();
                    let index = match (state.active, event.key().as_str()) {
                        (None, "ArrowUp") => count - 1,
                        (None, _) => 0,
                        (Some(index), "ArrowUp") => (index + count - 5.min(count)) % count,
                        (Some(index), _) => (index + 5) % count,
                    };
                    state.dispatch(PickerAction::Navigate(index));
                }
                "ArrowLeft" | "ArrowRight" if count > 0 && state.active.is_some() => {
                    event.prevent_default();
                    let index = state.active.unwrap_or_default();
                    let next = if event.key() == "ArrowLeft" {
                        (index + count - 1) % count
                    } else {
                        (index + 1) % count
                    };
                    state.dispatch(PickerAction::Navigate(next));
                }
                "Enter" | " " if state.active.is_some_and(|index| index < count) => {
                    event.prevent_default();
                    on_choose.emit(state.active.unwrap_or_default());
                }
                "Enter" => {
                    if let (Some(on_commit), Some(input)) =
                        (&on_commit, event.target_dyn_into::<HtmlInputElement>())
                    {
                        event.prevent_default();
                        let value = input.value();
                        if !value.trim().is_empty() {
                            on_commit.emit(value);
                        }
                    }
                }
                _ => {}
            }
        })
    };
    let on_focus = {
        let state = state.clone();
        let input_ref = input_ref.clone();
        Callback::from(move |_: FocusEvent| {
            if let Some(input) = input_ref.cast::<HtmlInputElement>() {
                state.dispatch(PickerAction::Focus(caret(&input)));
            }
        })
    };
    let on_blur = {
        let state = state.clone();
        Callback::from(move |_: FocusEvent| state.dispatch(PickerAction::Blur))
    };
    let on_click = {
        let state = state.clone();
        let input_ref = input_ref.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(input) = input_ref.cast::<HtmlInputElement>() {
                state.dispatch(PickerAction::Edit(caret(&input)));
            }
        })
    };
    let on_keyup = {
        let state = state.clone();
        let input_ref = input_ref.clone();
        Callback::from(move |event: KeyboardEvent| {
            if state.active.is_none()
                && matches!(
                    event.key().as_str(),
                    "ArrowLeft" | "ArrowRight" | "Home" | "End"
                )
            {
                if let Some(input) = input_ref.cast::<HtmlInputElement>() {
                    state.dispatch(PickerAction::Edit(caret(&input)));
                }
            }
        })
    };
    html! {
        <div class="relative" data-component="pinyin-input" data-mode="pinyin"
            data-state={if state.composing { "composing" } else { "ready" }}>
            <input id={props.id.clone()} ref={input_ref} type="text" role="combobox"
                aria-label={props.aria_label.clone()} aria-autocomplete="list"
                aria-expanded={(!candidates.is_empty()).to_string()}
                aria-controls={(!candidates.is_empty()).then_some(list_id.clone())}
                aria-activedescendant={active_id}
                lang="zh-Latn-pinyin" autocomplete="off" autocapitalize="off" spellcheck="false"
                data-chinese-input="" data-pinyin-input=""
                class="w-full rounded-xl border border-line bg-raised p-4 text-lg text-ink focus-visible:outline-2 focus-visible:outline-brand-action disabled:opacity-60"
                value={props.value.clone()} placeholder={props.placeholder.clone()} disabled={props.disabled}
                oninput={on_input} onkeydown={on_keydown} onkeyup={on_keyup} onclick={on_click}
                onfocus={on_focus} onblur={on_blur}/>
            {if candidates.is_empty() { Html::default() } else {
                html! { <SuggestionList id={list_id} {candidates} {active} {on_choose}/> }
            }}
        </div>
    }
}
