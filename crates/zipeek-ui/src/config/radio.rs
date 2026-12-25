use yew::TargetCast;
use std::sync::atomic::{AtomicUsize, Ordering};
use web_sys::wasm_bindgen::JsCast;
use web_sys::{HtmlElement, HtmlInputElement};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::ConfigLayout;
use crate::{attributes::DataAttributes, input::SelectOption};

static NEXT_RADIO_GROUP: AtomicUsize = AtomicUsize::new(1);

#[derive(Clone, PartialEq)]
pub struct RadioOption {
    pub option: SelectOption,
    pub title: Option<AttrValue>,
    pub data: DataAttributes,
}

impl RadioOption {
    pub fn new(value: impl ToString, label: impl ToString) -> Self {
        Self {
            option: SelectOption::new(value, label),
            title: None,
            data: DataAttributes::default(),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct RadioGroupProps {
    pub name: AttrValue,
    pub label: AttrValue,
    pub layout: ConfigLayout,
    pub options: Vec<RadioOption>,
    pub value: Option<AttrValue>,
    pub on_change: Callback<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub show_check: bool,
}

#[function_component(RadioGroup)]
pub fn radio_group(props: &RadioGroupProps) -> Html {
    let instance = use_state(|| NEXT_RADIO_GROUP.fetch_add(1, Ordering::Relaxed));
    let group = use_node_ref();
    let name = format!("{}-{}", props.name, *instance);
    let onchange = {
        let group = group.clone();
        let value = props.value.clone();
        let options = props.options.clone();
        let on_change = props.on_change.clone();
        let disabled = props.disabled;
        Callback::from(move |event: Event| {
            let Some(input) = event.target_dyn_into::<HtmlInputElement>() else { return; };
            let requested = input.value();
            input.set_checked(value.as_ref().is_some_and(|value| value.as_str() == requested.as_str()));
            if let Some(group) = group.cast::<HtmlElement>() {
                if let Ok(Some(selected)) = group.query_selector("input[data-selected='true']") {
                    if let Ok(selected) = selected.dyn_into::<HtmlInputElement>() {
                        selected.set_checked(true);
                    }
                }
            }
            if !disabled && value.as_ref().is_none_or(|value| value.as_str() != requested.as_str()) {
                if let Some(option) = options.iter().find(|option| {
                    !option.option.disabled && option.option.value.as_str() == requested.as_str()
                }) {
                    on_change.emit(option.option.value.clone());
                }
            }
        })
    };
    html! {
        <div
            ref={group}
            data-ui="radio-group"
            role="radiogroup"
            aria-label={props.label.clone()}
            aria-disabled={props.disabled.to_string()}
            data-disabled={props.disabled.to_string()}
            data-variant={match props.layout { ConfigLayout::Segments => "segments", ConfigLayout::Cards => "cards", ConfigLayout::List => "list" }}
            data-value={props.value.clone()}
            {onchange}
        >
            {for props.options.iter().map(|choice| {
                let option = &choice.option;
                let selected = props.value.as_ref() == Some(&option.value);
                let disabled = props.disabled || option.disabled;
                html! {
                    <label
                        key={option.value.to_string()}
                        data-part="option"
                        data-selected={selected.to_string()}
                        data-disabled={disabled.to_string()}
                        title={choice.title.clone()}
                    >
                        {choice.data.apply(html! {
                            <input
                                type="radio"
                                data-part="input"
                                data-selected={selected.to_string()}
                                name={name.clone()}
                                value={option.value.clone()}
                                checked={selected}
                                disabled={disabled}
                            />
                        })}
                        <span
                            data-part="indicator"
                            aria-hidden="true"
                        ><span data-part="mark" /></span>
                        if let Some(icon) = option.icon {
                            <span
                                data-part="icon"
                                aria-hidden="true"
                            ><Icon data={icon} width="20px" height="20px" /></span>
                        }
                        <span data-part="content">
                            <span
                                data-part="label"
                            >
                                {&option.label}
                            </span>
                            if let Some(description) = &option.description {
                                <span
                                    data-part="description"
                                >
                                    {description}
                                </span>
                            }
                        </span>
                        if selected && props.show_check {
                            <span
                                data-part="check"
                                aria-hidden="true"
                            ><Icon data={IconData::LUCIDE_CHECK} width="16px" height="16px" /></span>
                        }
                    </label>
                }
            })}
        </div>
    }
}
