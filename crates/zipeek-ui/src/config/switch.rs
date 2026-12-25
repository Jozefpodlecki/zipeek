use crate::attributes::DataAttributes;
use crate::input::SwitchControl;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SwitchProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub description: AttrValue,
    pub checked: bool,
    pub on_change: Callback<bool>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(Switch)]
pub fn switch(props: &SwitchProps) -> Html {
    switch_surface(props, "row")
}

fn switch_surface(props: &SwitchProps, variant: &'static str) -> Html {
    html! {
        <label
            data-ui="switch"
            data-variant={variant}
            data-checked={props.checked.to_string()}
            data-disabled={props.disabled.to_string()}
        >
            <span data-part="content">
                <span data-part="label">{&props.label}</span>
                if !props.description.is_empty() {
                    <span
                        data-part="description"
                    >
                        {&props.description}
                    </span>
                }
            </span>
            <SwitchControl
                checked={props.checked}
                disabled={props.disabled}
                on_change={props.on_change.clone()}
                data={props.data.clone()}
            />
        </label>
    }
}

#[function_component(SwitchCard)]
pub fn switch_card(props: &SwitchProps) -> Html {
    switch_surface(props, "card")
}
