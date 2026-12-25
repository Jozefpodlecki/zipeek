use crate::listener::ScopedListener;
use super::dropdown::*;
use super::*;
use crate::attributes::DataAttributes;
use web_sys::wasm_bindgen::JsCast;
use web_sys::{Event, EventTarget, HtmlInputElement};
use yew::prelude::*;

/// Remote suggestions carry the exact query they resolve. The feature owns
/// request admission, cancellation, debounce and generation fencing.
#[derive(Clone, PartialEq)]
pub enum AutocompleteOptions {
    Local(Vec<SelectOption>),
    Pending { query: AttrValue, options: Vec<SelectOption> },
    Remote { query: AttrValue, options: Vec<SelectOption> },
    Failed { query: AttrValue, options: Vec<SelectOption>, message: AttrValue },
}

impl AutocompleteOptions {
    fn contents(&self, query: &AttrValue) -> DropdownContents {
        match self {
            Self::Local(options) => {
                let normalized = query.trim().to_lowercase();
                DropdownContents::Options(options.iter()
                    .filter(|option| option.matches(&normalized)).cloned().collect())
            }
            Self::Remote { query: resolved, options } if resolved == query => {
                DropdownContents::Options(options.clone())
            }
            Self::Pending { query: resolved, options } if resolved == query => {
                DropdownContents::Pending(options.clone())
            }
            Self::Failed { query: resolved, options, message } if resolved == query => {
                DropdownContents::Failed { options: options.clone(), message: message.clone() }
            }
            // Pending, obsolete successes and obsolete errors must not expose
            // options belonging to a different query.
            _ => DropdownContents::Pending(Vec::new()),
        }
    }
}

#[derive(Default)]
struct Composition {
    active: bool,
    // Some engines dispatch an additional input after compositionend.
    committed: Option<AttrValue>,
}

fn target_value(target: Option<EventTarget>) -> Option<AttrValue> {
    target?.dyn_into::<HtmlInputElement>().ok().map(|input| input.value().into())
}

#[derive(Properties, PartialEq)]
pub struct AutocompleteProps {
    pub suggestions: AutocompleteOptions,
    pub query: AttrValue,
    pub on_query_change: Callback<AttrValue>,
    /// One selection event lets the owner update query and value atomically.
    pub on_select: Callback<SelectOption>,
    pub label: AttrValue,
    #[prop_or_default]
    pub node_ref: Option<NodeRef>,
    #[prop_or_default]
    pub maxlength: Option<AttrValue>,
    #[prop_or_default]
    pub keep_open_on_select: bool,
    #[prop_or_default]
    pub open_on_focus: bool,
    #[prop_or_default]
    pub root_class: Classes,
    #[prop_or_default]
    pub search: bool,
    #[prop_or_else(|| AttrValue::from("No matching options"))]
    pub empty_text: AttrValue,
    #[prop_or_default]
    pub value: Option<AttrValue>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub min_chars: usize,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub style: FieldStyle,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(Autocomplete)]
pub fn autocomplete(props: &AutocompleteProps) -> Html {
    let anchor = use_node_ref();
    let dropdown = use_dropdown(props.disabled, props.node_ref.clone().unwrap_or(anchor));
    let composition = use_mut_ref(Composition::default);
    // Only uncommitted IME input is local; the caller still owns the query.
    let composition_draft = use_state_eq(|| None::<AttrValue>);
    let enough_input = props.query.trim().chars().count() >= props.min_chars;
    let contents = if enough_input && composition_draft.is_none() && !props.disabled {
        props.suggestions.contents(&props.query)
    } else {
        DropdownContents::Options(Vec::new())
    };
    let options = contents.options();
    {
        let dropdown = dropdown.clone();
        let composition = composition.clone();
        let draft = composition_draft.clone();
        use_effect_with((props.disabled, enough_input), move |(disabled, enough)| {
            if *disabled {
                *composition.borrow_mut() = Composition::default();
                draft.set(None);
            }
            if *disabled || !*enough {
                dropdown.close();
            }
        });
    }
    let commit = {
        let dropdown = dropdown.clone();
        let options = options.to_vec();
        let on_select = props.on_select.clone();
        let disabled = props.disabled;
        let query = props.query.clone();
        let composition = composition.clone();
        let keep_open = props.keep_open_on_select;
        Callback::from(move |value: AttrValue| {
            let current_query = dropdown.anchor.cast::<HtmlInputElement>()
                .is_some_and(|input| input.value() == query.as_str());
            if disabled || !current_query || composition.borrow().active || !dropdown.is_open() {
                return;
            }
            if let Some(option) = options.iter().find(|option| !option.disabled && option.value == value) {
                if !keep_open {
                    dropdown.close();
                } else {
                    dropdown.highlight(None);
                }
                on_select.emit(option.clone());
            }
        })
    };
    let publish_query = {
        let dropdown = dropdown.clone();
        let on_query_change = props.on_query_change.clone();
        let disabled = props.disabled;
        let min_chars = props.min_chars;
        Callback::from(move |value: AttrValue| {
            if disabled {
                return;
            }
            let eligible = value.trim().chars().count() >= min_chars;
            on_query_change.emit(value);
            if eligible && dropdown.anchor_focused() {
                dropdown.open(None);
            } else {
                dropdown.close();
            }
        })
    };
    // Native composition listeners are scoped to this input. Use the current
    // callback without recreating listeners as the parent query changes.
    let current_publish = use_mut_ref({
        let publish_query = publish_query.clone();
        move || publish_query
    });
    *current_publish.borrow_mut() = publish_query.clone();
    {
        let dropdown = dropdown.clone();
        let composition = composition.clone();
        let draft = composition_draft.clone();
        let current_publish = current_publish.clone();
        use_effect_with(props.disabled, move |disabled| {
            let mut listeners = Vec::new();
            if !*disabled && let Some(input) = dropdown.anchor.cast::<HtmlInputElement>() {
                let target = input.unchecked_into::<EventTarget>();
                let start_composition = composition.clone();
                let start_draft = draft.clone();
                let start_dropdown = dropdown.clone();
                if let Some(listener) = ScopedListener::new(target.clone(), "compositionstart", false, move |event: Event| {
                    *start_composition.borrow_mut() = Composition { active: true, committed: None };
                    start_draft.set(target_value(event.target()));
                    start_dropdown.close();
                }) {
                    listeners.push(listener);
                }
                if let Some(listener) = ScopedListener::new(target, "compositionend", false, move |event: Event| {
                    let value = target_value(event.target());
                    *composition.borrow_mut() = Composition { active: false, committed: value.clone() };
                    draft.set(None);
                    if let Some(value) = value {
                        let publish = current_publish.borrow().clone();
                        publish.emit(value);
                    }
                }) {
                    listeners.push(listener);
                }
            }
            move || drop(listeners)
        });
    }
    {
        let composition = composition.clone();
        use_effect_with(props.query.clone(), move |query| {
            let mut state = composition.borrow_mut();
            if state.committed.as_ref().is_some_and(|committed| committed != query) {
                state.committed = None;
            }
        });
    }
    {
        let dropdown = dropdown.clone();
        let composition = composition.clone();
        use_effect_with((props.query.clone(), props.open_on_focus, props.disabled, enough_input), move |(_, open_on_focus, disabled, enough)| {
            if *open_on_focus && !*disabled && *enough && !composition.borrow().active && dropdown.anchor_focused() && !dropdown.is_open() {
                dropdown.open(None);
            }
        });
    }
    let on_input = {
        let dropdown = dropdown.clone();
        let composition = composition.clone();
        let draft = composition_draft.clone();
        let publish_query = publish_query.clone();
        Callback::from(move |event: InputEvent| {
            let Some(value) = target_value(event.target()) else {
                return;
            };
            let mut state = composition.borrow_mut();
            if event.is_composing() || state.active {
                state.active = true;
                drop(state);
                draft.set(Some(value));
                dropdown.close();
                return;
            }
            let duplicate = state.committed.take().as_ref() == Some(&value);
            drop(state);
            if !duplicate {
                publish_query.emit(value);
            }
        })
    };
    let on_click = {
        let dropdown = dropdown.clone();
        let composition = composition.clone();
        Callback::from(move |_: MouseEvent| {
            if enough_input && !composition.borrow().active && !dropdown.is_open() {
                dropdown.open(None);
            }
        })
    };
    let on_focus = props.open_on_focus.then(|| {
        let dropdown = dropdown.clone();
        let composition = composition.clone();
        Callback::from(move |_: FocusEvent| {
            if enough_input && !composition.borrow().active && !dropdown.is_open() {
                dropdown.open(None);
            }
        })
    });
    let on_keydown = {
        let dropdown = dropdown.clone();
        let options = options.to_vec();
        let commit = commit.clone();
        let composition = composition.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.is_composing() || event.key_code() == 229 || composition.borrow().active
                || event.ctrl_key() || event.meta_key() || event.alt_key()
            {
                return;
            }
            let open = dropdown.is_open();
            match event.key().as_str() {
                "ArrowDown" | "ArrowUp" if enough_input => {
                    event.prevent_default();
                    let direction = if event.key() == "ArrowDown" { OptionDirection::Next } else { OptionDirection::Previous };
                    let next = next_enabled(&options, dropdown.active(&options), direction);
                    if open {
                        dropdown.highlight(next);
                    } else {
                        dropdown.open(next);
                    }
                }
                "Enter" if open => {
                    if let Some(value) = dropdown.active(&options) {
                        event.prevent_default();
                        commit.emit(value.clone());
                    }
                }
                "Escape" if open => {
                    event.prevent_default();
                    event.stop_propagation();
                    dropdown.close();
                }
                "Tab" => dropdown.close(),
                _ => (),
            }
        })
    };
    html! {
        <div
            class={props.root_class.clone()}
            data-ui="autocomplete"
            data-variant={if props.style == FieldStyle::SearchInline { "search-inline" } else { "default" }}
            data-state={dropdown.state()}
            data-disabled={props.disabled.to_string()}
            data-invalid={props.invalid.to_string()}
            data-composing={composition_draft.is_some().to_string()}
        >
            <Combobox
                class={classes!(props.style.class(), props.class.clone())}
                node_ref={dropdown.anchor.clone()}
                id={props.id.clone()}
                label={props.label.clone()}
                search={props.search}
                maxlength={props.maxlength.clone()}
                value={composition_draft.as_ref().unwrap_or(&props.query).clone()}
                placeholder={props.placeholder.clone()}
                disabled={props.disabled}
                invalid={props.invalid}
                expanded={dropdown.expanded()}
                controls={dropdown.list_id()}
                active_id={dropdown.active_id(options)}
                autocomplete="off"
                on_input={on_input}
                on_keydown={on_keydown}
                on_click={on_click}
                {on_focus}
                on_blur={dropdown.on_blur()}
                data={props.data.clone()}
            />
            <DropdownPopup
                dropdown={dropdown}
                {contents}
                selected={props.value.clone()}
                label={Some(props.label.clone())}
                on_select={commit}
                empty_text={props.empty_text.clone()}
            />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_results_are_admitted_only_for_the_exact_query() {
        let options = AutocompleteOptions::Remote {
            query: "han".into(),
            options: vec![SelectOption::new("han", "Hanzi")],
        };
        assert!(matches!(options.contents(&"hanyu".into()), DropdownContents::Pending(_)));
        assert_eq!(options.contents(&"han".into()).options().len(), 1);
    }

    #[test]
    fn obsolete_results_hide_options_and_current_pending_preserves_local_options() {
        let failure = AutocompleteOptions::Failed { query: "han".into(), options: vec![SelectOption::new("known", "Known")], message: "Unavailable".into() };
        assert!(matches!(failure.contents(&"hanyu".into()), DropdownContents::Pending(_)));
        assert!(matches!(failure.contents(&"han".into()), DropdownContents::Failed { .. }));
        let pending = AutocompleteOptions::Pending { query: "han".into(), options: vec![SelectOption::new("known", "Known")] };
        assert_eq!(pending.contents(&"han".into()).options().len(), 1);
        assert!(pending.contents(&"other".into()).options().is_empty());
        assert_eq!(failure.contents(&"han".into()).options().len(), 1);
        assert!(failure.contents(&"other".into()).options().is_empty());
    }

    #[test]
    fn local_filtering_is_case_insensitive_and_uses_option_metadata() {
        let local = AutocompleteOptions::Local(vec![
            SelectOption::new("zh", "Mandarin"),
            SelectOption { description: Some("Korean".into()), ..SelectOption::new("ko", "한국어") },
        ]);
        assert_eq!(local.contents(&"MAND".into()).options()[0].value.as_str(), "zh");
        assert_eq!(local.contents(&"korean".into()).options()[0].value.as_str(), "ko");
        assert!(local.contents(&"xyz".into()).options().is_empty());
    }
}
