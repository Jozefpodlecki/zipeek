use yew::prelude::*;

use crate::attributes::DataAttributes;

pub const BADGE_CLASS: &str =
    "rounded-md border border-line bg-raised px-2 py-0.5 text-xs font-medium text-muted";

#[derive(Properties, PartialEq)]
pub struct BadgeProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or_default]
    pub data: DataAttributes,
    pub children: Children,
}

#[function_component(Badge)]
pub fn badge(props: &BadgeProps) -> Html {
    props.data.apply(html! {
        <span
            class={classes!(BADGE_CLASS, props.class.clone())}
            title={props.title.clone()}
        >
            {for props.children.iter()}
        </span>
    })
}
