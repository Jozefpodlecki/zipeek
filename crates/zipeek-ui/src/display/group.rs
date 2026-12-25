use yew::prelude::*;

use crate::attributes::DataAttributes;

#[derive(Properties, PartialEq)]
pub struct BadgeGroupProps {
    pub label: AttrValue,
    pub children: Children,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(BadgeGroup)]
pub fn badge_group(props: &BadgeGroupProps) -> Html {
    let class = classes!(
        "mt-1",
        "flex",
        "flex-wrap",
        "justify-center",
        "gap-1",
        props.class.clone()
    );
    props.data.apply(html! {
        <span
            {class}
            aria-label={props.label.clone()}
        >
            {for props.children.iter()}
        </span>
    })
}
