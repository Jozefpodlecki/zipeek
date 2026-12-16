use yew::prelude::*;

use super::{Spinner, SpinnerSize};

#[derive(Properties, PartialEq)]
pub struct LoadingStateProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub inline: bool,
    #[prop_or_default]
    pub size: Option<SpinnerSize>,
    #[prop_or_default]
    pub busy: Option<AttrValue>,
}

#[function_component(LoadingState)]
pub fn loading_state(props: &LoadingStateProps) -> Html {
    let size = props.size.unwrap_or(if props.inline {
        SpinnerSize::Compact
    } else {
        SpinnerSize::Standard
    });
    if props.inline {
        html! {
            <span
                class={props.class.clone()}
                role="status"
                aria-label={props.label.clone()}
                aria-busy={props.busy.clone()}
            >
                <Spinner {size} />
            </span>
        }
    } else {
        html! {
            <div
                class={props.class.clone()}
                role="status"
                aria-label={props.label.clone()}
                aria-busy={props.busy.clone()}
            >
                <Spinner {size} />
            </div>
        }
    }
}
