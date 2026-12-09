use yew::prelude::*;

use super::Spinner;

#[derive(Properties, PartialEq)]
pub struct LoadingStateProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub inline: bool,
    #[prop_or_default]
    pub busy: Option<AttrValue>,
}

#[function_component(LoadingState)]
pub fn loading_state(props: &LoadingStateProps) -> Html {
    if props.inline {
        html! {
            <span class={props.class.clone()} role="status" aria-label={props.label.clone()} aria-busy={props.busy.clone()}>
                <Spinner />
            </span>
        }
    } else {
        html! {
            <div class={props.class.clone()} role="status" aria-label={props.label.clone()} aria-busy={props.busy.clone()}>
                <Spinner />
            </div>
        }
    }
}
