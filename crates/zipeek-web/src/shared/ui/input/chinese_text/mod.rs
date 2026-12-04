mod state;

use wasm_bindgen::JsCast;
use web_sys::{
    CompositionEvent, EventTarget, HtmlInputElement, HtmlTextAreaElement, InputEvent, KeyboardEvent,
};
use yew::prelude::*;

use state::{ChineseInputAction, ChineseInputState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChineseInputMode {
    Hanzi,
    Pinyin,
    Latin,
}

impl ChineseInputMode {
    fn id(self) -> &'static str {
        match self {
            Self::Hanzi => "hanzi",
            Self::Pinyin => "pinyin",
            Self::Latin => "latin",
        }
    }

    fn language(self) -> &'static str {
        match self {
            Self::Hanzi => "zh-CN",
            Self::Pinyin => "zh-Latn-pinyin",
            Self::Latin => "en",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ChineseTextInputProps {
    pub id: AttrValue,
    pub aria_label: AttrValue,
    pub value: String,
    pub mode: ChineseInputMode,
    pub on_change: Callback<String>,
    #[prop_or_default]
    pub on_commit: Option<Callback<String>>,
    #[prop_or_default]
    pub on_composition: Option<Callback<bool>>,
    #[prop_or_default]
    pub placeholder: AttrValue,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub multiline: bool,
    #[prop_or(3)]
    pub rows: u32,
    #[prop_or_default]
    pub max_length: Option<u32>,
    #[prop_or_default]
    pub class: Classes,
}

fn target_value(target: Option<EventTarget>) -> Option<String> {
    let target = target?;
    target
        .dyn_ref::<HtmlInputElement>()
        .map(HtmlInputElement::value)
        .or_else(|| {
            target
                .dyn_ref::<HtmlTextAreaElement>()
                .map(HtmlTextAreaElement::value)
        })
}

#[function_component(ChineseTextInput)]
pub fn chinese_text_input(props: &ChineseTextInputProps) -> Html {
    let state = use_reducer(|| ChineseInputState::new(props.value.clone()));
    let composing_now = use_mut_ref(|| false);
    let input_ref = use_node_ref();

    {
        let state = state.clone();
        let composing_now = composing_now.clone();
        use_effect_with(
            (props.value.clone(), props.disabled),
            move |(value, disabled)| {
                if *disabled {
                    *composing_now.borrow_mut() = false;
                    state.dispatch(ChineseInputAction::CancelComposition);
                }
                state.dispatch(ChineseInputAction::External(value.clone()));
            },
        );
    }

    let on_input = {
        let state = state.clone();
        let composing_now = composing_now.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |event: InputEvent| {
            let Some(value) = target_value(event.target()) else {
                return;
            };
            if event.is_composing() || *composing_now.borrow() {
                return;
            }
            state.dispatch(ChineseInputAction::Input(value.clone()));
            on_change.emit(value);
        })
    };
    let on_composition_start = {
        let state = state.clone();
        let composing_now = composing_now.clone();
        let on_composition = props.on_composition.clone();
        Callback::from(move |_: CompositionEvent| {
            *composing_now.borrow_mut() = true;
            state.dispatch(ChineseInputAction::StartComposition);
            if let Some(on_composition) = &on_composition {
                on_composition.emit(true);
            }
        })
    };
    let on_composition_end = {
        let state = state.clone();
        let composing_now = composing_now.clone();
        let on_change = props.on_change.clone();
        let on_composition = props.on_composition.clone();
        Callback::from(move |event: CompositionEvent| {
            *composing_now.borrow_mut() = false;
            let value = target_value(event.target());
            if let Some(value) = value {
                state.dispatch(ChineseInputAction::EndComposition(value.clone()));
                on_change.emit(value);
            } else {
                state.dispatch(ChineseInputAction::CancelComposition);
            }
            if let Some(on_composition) = &on_composition {
                on_composition.emit(false);
            }
        })
    };
    {
        let input_ref = input_ref.clone();
        let on_composition_start = on_composition_start.clone();
        let on_composition_end = on_composition_end.clone();
        use_effect_with(props.multiline, move |_| {
            let listeners = input_ref.cast::<web_sys::Element>().map(|element| {
                let start =
                    gloo::events::EventListener::new(&element, "compositionstart", move |event| {
                        if let Some(event) = event.dyn_ref::<CompositionEvent>() {
                            on_composition_start.emit(event.clone());
                        }
                    });
                let end =
                    gloo::events::EventListener::new(&element, "compositionend", move |event| {
                        if let Some(event) = event.dyn_ref::<CompositionEvent>() {
                            on_composition_end.emit(event.clone());
                        }
                    });
                (start, end)
            });
            move || drop(listeners)
        });
    }
    let on_keydown = {
        let on_commit = props.on_commit.clone();
        let composing_now = composing_now.clone();
        let multiline = props.multiline;
        Callback::from(move |event: KeyboardEvent| {
            if event.key() != "Enter"
                || event.is_composing()
                || event.key_code() == 229
                || *composing_now.borrow()
                || multiline
            {
                return;
            }
            if let Some(on_commit) = &on_commit {
                if let Some(value) = target_value(event.target()) {
                    event.prevent_default();
                    if !value.trim().is_empty() {
                        on_commit.emit(value);
                    }
                }
            }
        })
    };
    let max_length = props.max_length.map(|length| length.to_string());
    let state_name = if state.composing {
        "composing"
    } else {
        "ready"
    };
    let classes = classes!(
        "w-full",
        "rounded-xl",
        "border",
        "border-line",
        "bg-raised",
        "p-4",
        props.class.is_empty().then_some("text-lg"),
        "text-ink",
        "focus-visible:outline-2",
        "focus-visible:outline-brand-action",
        "disabled:opacity-60",
        props.class.clone(),
    );

    html! {
        <div
            data-component="chinese-text-input"
            data-mode={props.mode.id()}
            data-state={state_name}
        >
            {if props.multiline {
                html! {
                    <textarea
                        id={props.id.clone()}
                        aria-label={props.aria_label.clone()}
                        lang={props.mode.language()}
                        rows={props.rows.to_string()}
                        maxlength={max_length.clone()}
                        autocomplete="off"
                        spellcheck="false"
                        data-chinese-input=""
                        ref={input_ref.clone()}
                        class={classes.clone()}
                        placeholder={props.placeholder.clone()}
                        value={state.draft.clone()}
                        disabled={props.disabled}
                        oninput={on_input.clone()}
                        onkeydown={on_keydown.clone()}
                    />
                }
            } else {
                html! {
                    <input
                        id={props.id.clone()}
                        type="text"
                        aria-label={props.aria_label.clone()}
                        lang={props.mode.language()}
                        maxlength={max_length}
                        autocomplete="off"
                        spellcheck="false"
                        data-chinese-input=""
                        ref={input_ref.clone()}
                        class={classes}
                        placeholder={props.placeholder.clone()}
                        value={state.draft.clone()}
                        disabled={props.disabled}
                        oninput={on_input}
                        onkeydown={on_keydown}
                    />
                }
            }}
        </div>
    }
}
