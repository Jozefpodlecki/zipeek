use super::dropdown::*;
use super::*;
pub use super::dropdown::SelectionIndicator;
use crate::attributes::DataAttributes;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Default)]
struct TypeAhead {
    prefix: String,
    last_key_ms: f64,
}

impl TypeAhead {
    fn search(&mut self, key: &str, timestamp: f64) -> (&str, bool) {
        if timestamp - self.last_key_ms > 700.0 {
            self.prefix.clear();
        }
        self.last_key_ms = timestamp;
        let key = key.to_lowercase();
        let cycle = self.prefix == key;
        if !cycle {
            self.prefix.push_str(&key);
        }
        (&self.prefix, cycle)
    }
}

#[derive(Properties, PartialEq)]
pub struct SelectFieldProps {
    pub options: Vec<SelectOption>,
    #[prop_or_default]
    pub indicator: SelectionIndicator,
    pub on_change: Callback<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub style: FieldStyle,
    #[prop_or_default]
    pub value: Option<AttrValue>,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_else(|| AttrValue::from("Select an option…"))]
    pub placeholder: AttrValue,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(SelectField)]
pub fn select_field(props: &SelectFieldProps) -> Html {
    let anchor = use_node_ref();
    let dropdown = use_dropdown(props.disabled, anchor);
    let typeahead = use_mut_ref(TypeAhead::default);
    let selected = props.value.as_ref().and_then(|value| {
        props.options.iter().find(|option| &option.value == value)
    });
    let initial = selected.filter(|option| !option.disabled).map(|option| option.value.clone());
    let commit = {
        let dropdown = dropdown.clone();
        let on_change = props.on_change.clone();
        let previous = props.value.clone();
        let options = props.options.clone();
        let disabled = props.disabled;
        Callback::from(move |value: AttrValue| {
            if disabled || !dropdown.is_open() || !options.iter().any(|option| !option.disabled && option.value == value) {
                return;
            }
            dropdown.close();
            if previous.as_ref() != Some(&value) {
                on_change.emit(value);
            }
        })
    };
    let on_click = {
        let dropdown = dropdown.clone();
        let initial = initial.clone().or_else(|| first_enabled(&props.options));
        let typeahead = typeahead.clone();
        Callback::from(move |event: MouseEvent| {
            event.prevent_default();
            typeahead.borrow_mut().prefix.clear();
            if dropdown.is_open() {
                dropdown.close();
            } else {
                dropdown.open(initial.clone());
            }
        })
    };
    let on_keydown = {
        let dropdown = dropdown.clone();
        let options = props.options.clone();
        let commit = commit.clone();
        let typeahead = typeahead.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.is_composing() || event.key_code() == 229 || event.ctrl_key() || event.meta_key() || event.alt_key() {
                return;
            }
            let open = dropdown.is_open();
            let active = dropdown.active(&options).or(initial.as_ref());
            match event.key().as_str() {
                "ArrowDown" | "ArrowUp" => {
                    event.prevent_default();
                    let direction = if event.key() == "ArrowDown" { OptionDirection::Next } else { OptionDirection::Previous };
                    if open {
                        dropdown.highlight(next_enabled(&options, active, direction));
                    } else {
                        dropdown.open(initial.clone().or_else(|| next_enabled(&options, None, direction)));
                    }
                }
                "Home" | "End" => {
                    event.prevent_default();
                    let value = if event.key() == "Home" { first_enabled(&options) } else { last_enabled(&options) };
                    if open {
                        dropdown.highlight(value);
                    } else {
                        dropdown.open(value);
                    }
                }
                "Enter" | " " => {
                    event.prevent_default();
                    if open {
                        if let Some(value) = dropdown.active(&options) {
                            commit.emit(value.clone());
                        }
                    } else {
                        dropdown.open(initial.clone().or_else(|| first_enabled(&options)));
                    }
                }
                "Escape" if open => {
                    event.prevent_default();
                    event.stop_propagation();
                    dropdown.close();
                    typeahead.borrow_mut().prefix.clear();
                }
                "Tab" => dropdown.close(),
                key if key.chars().count() == 1 => {
                    event.prevent_default();
                    let mut search = typeahead.borrow_mut();
                    if !open {
                        search.prefix.clear();
                    }
                    let (prefix, cycle) = search.search(key, event.time_stamp());
                    let value = prefix_match(&options, active, prefix, cycle || prefix.chars().count() == 1);
                    if let Some(value) = value {
                        if open {
                            dropdown.highlight(Some(value));
                        } else {
                            dropdown.open(Some(value));
                        }
                    }
                }
                _ => (),
            }
        })
    };
    let trigger = props.data.apply(html! {
        <button
            ref={dropdown.anchor.clone()}
            type="button"
            role="combobox"
            aria-haspopup="listbox"
            id={props.id.clone()}
            aria-label={props.label.clone()}
            title={props.title.clone()}
            aria-expanded={dropdown.expanded().to_string()}
            aria-controls={dropdown.list_id()}
            aria-activedescendant={dropdown.active_id(&props.options)}
            aria-invalid={props.invalid.then_some("true")}
            popovertarget={dropdown.popup_id()}
            disabled={props.disabled}
            data-part="trigger"
            data-value={props.value.clone()}
            data-placeholder={selected.is_none().to_string()}
            class={classes!(props.style.class(), props.class.clone())}
            onclick={on_click}
            onkeydown={on_keydown}
            onblur={dropdown.on_blur()}
        >
            if let Some(icon) = selected.and_then(|option| option.icon) {
                <Icon
                    data={icon}
                    width="18px"
                    height="18px"
                    class="shrink-0"
                />
            }
            <span
                data-part="value"
            >
                {selected.map_or_else(|| props.placeholder.clone(), |option| option.label.clone())}
            </span>
            <span data-part="indicator"><Icon data={IconData::LUCIDE_CHEVRON_DOWN} width="16px" height="16px" /></span>
        </button>
    });
    html! {
        <div
            data-ui="select"
            data-state={dropdown.state()}
            data-disabled={props.disabled.to_string()}
            data-invalid={props.invalid.to_string()}
        >
            {trigger}
            <DropdownPopup
                dropdown={dropdown}
                contents={DropdownContents::Options(props.options.clone())}
                label={props.label.clone()}
                selected={props.value.clone()}
                indicator={props.indicator}
                on_select={commit}
            />
        </div>
    }
}
