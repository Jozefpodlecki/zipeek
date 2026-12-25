use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::attributes::DataAttributes;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckState {
    Unchecked,
    Checked,
    Indeterminate,
}

impl From<bool> for CheckState {
    fn from(checked: bool) -> Self {
        if checked { Self::Checked } else { Self::Unchecked }
    }
}

impl CheckState {
    fn checked(self) -> bool {
        self == Self::Checked
    }

    fn next_checked(self) -> bool {
        self != Self::Checked
    }

    fn attribute(self) -> &'static str {
        match self {
            Self::Unchecked => "false",
            Self::Checked => "true",
            Self::Indeterminate => "mixed",
        }
    }

    fn apply(self, input: &HtmlInputElement) {
        input.set_checked(self.checked());
        input.set_indeterminate(self == Self::Indeterminate);
    }
}

#[derive(Properties, PartialEq)]
pub struct CheckboxProps {
    pub state: CheckState,
    pub on_change: Callback<bool>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(Checkbox)]
pub fn checkbox(props: &CheckboxProps) -> Html {
    html! { <ToggleInput state={props.state} on_change={props.on_change.clone()}
        class={props.class.clone()} disabled={props.disabled} label={props.label.clone()}
        data={props.data.clone()} /> }
}

#[derive(Properties, PartialEq)]
pub struct SwitchControlProps {
    pub checked: bool,
    pub on_change: Callback<bool>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(SwitchControl)]
pub fn switch_control(props: &SwitchControlProps) -> Html {
    html! { <ToggleInput state={CheckState::from(props.checked)} as_switch=true
        on_change={props.on_change.clone()} class={props.class.clone()}
        disabled={props.disabled} label={props.label.clone()} data={props.data.clone()} /> }
}

#[derive(Properties, PartialEq)]
struct ToggleInputProps {
    state: CheckState,
    on_change: Callback<bool>,
    class: Classes,
    disabled: bool,
    label: Option<AttrValue>,
    data: DataAttributes,
    #[prop_or_default]
    as_switch: bool,
}

#[function_component(ToggleInput)]
fn toggle_input(props: &ToggleInputProps) -> Html {
    let input = use_node_ref();
    let state = props.state;
    {
        let input = input.clone();
        use_effect_with(state, move |state| {
            if let Some(input) = input.cast::<HtmlInputElement>() {
                state.apply(&input);
            }
        });
    }
    let onchange = {
        let on_change = props.on_change.clone();
        let disabled = props.disabled;
        Callback::from(move |event: Event| {
            // Native activation mutates checked/indeterminate before change. Restore
            // the controlled state until the owner accepts the requested value.
            if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                state.apply(&input);
                if !disabled {
                    on_change.emit(state.next_checked());
                }
            }
        })
    };
    html! {
        <span
            data-ui={if props.as_switch { "switch-control" } else { "checkbox" }}
            data-checked={state.attribute()}
            data-disabled={props.disabled.to_string()}
            class={props.class.clone()}
        >
            {props.data.apply(html! {
                <input
                    ref={input}
                    type="checkbox"
                    role={props.as_switch.then_some("switch")}
                    data-part="input"
                    data-checked={state.attribute()}
                    aria-checked={state.attribute()}
                    checked={state.checked()}
                    disabled={props.disabled}
                    aria-label={props.label.clone()}
                    {onchange}
                />
            })}
            <span
                data-part="indicator"
                aria-hidden="true"
            ><span data-part="mark" /></span>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_activation_requests_checked_and_binary_states_toggle() {
        assert!(CheckState::Indeterminate.next_checked());
        assert!(CheckState::Unchecked.next_checked());
        assert!(!CheckState::Checked.next_checked());
        assert_eq!(CheckState::Indeterminate.attribute(), "mixed");
    }
}
