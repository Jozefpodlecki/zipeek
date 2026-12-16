use crate::layout::FlowStyle;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ActionToolbarProps {
    #[prop_or_default]
    pub label: Option<AttrValue>,
    pub children: Children,
}

#[function_component(ActionToolbar)]
pub fn action_toolbar(props: &ActionToolbarProps) -> Html {
    html! {
        <div
            class={FlowStyle::ActionRow.class()}
            aria-label={props.label.clone()}
        >
            {for props.children.iter()}
        </div>
    }
}
