use yew::prelude::*;
use crate::attributes::DataAttributes;

#[derive(Properties, PartialEq)]
pub struct DisclosurePanelProps {
    pub summary: Html,
    pub class: Classes,
    pub summary_class: Classes,
    #[prop_or_default]
    pub data: DataAttributes,
    pub children: Children,
}

#[function_component(DisclosurePanel)]
pub fn disclosure_panel(props: &DisclosurePanelProps) -> Html {
    props.data.apply(html! {
        <details class={props.class.clone()}>
            <summary class={props.summary_class.clone()}>{props.summary.clone()}</summary>
            {for props.children.iter()}
        </details>
    })
}
