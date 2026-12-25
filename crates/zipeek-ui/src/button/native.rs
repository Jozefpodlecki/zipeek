use super::*;
use crate::attributes::DataAttributes;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ButtonProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub variant: ButtonVariant,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub data: DataAttributes,
    #[prop_or_default]
    pub controls: Option<AttrValue>,
    #[prop_or_default]
    pub busy: Option<AttrValue>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub tabindex: Option<AttrValue>,
    #[prop_or_default]
    pub on_click: Option<Callback<MouseEvent>>,
    #[prop_or_default]
    pub kind: ButtonKind,
    #[prop_or_default]
    pub pressed: Option<AttrValue>,
    #[prop_or_default]
    pub expanded: Option<AttrValue>,
    #[prop_or_default]
    pub node_ref: NodeRef,
    pub children: Children,
}

#[function_component(Button)]
pub fn button(props: &ButtonProps) -> Html {
    let class = classes!(props.variant.class(), props.class.clone());
    props.data.apply(html! {
        <button
            type={props.kind.native_type()}
            {class}
            disabled={props.disabled}
            title={props.title.clone()}
            aria-label={props.label.clone()}
            aria-pressed={props.pressed.clone()}
            aria-expanded={props.expanded.clone()}
            aria-controls={props.controls.clone()}
            aria-busy={props.busy.clone()}
            id={props.id.clone()}
            tabindex={props.tabindex.clone()}
            ref={props.node_ref.clone()}
            onclick={props.on_click.clone()}
        >
            {for props.children.iter()}
        </button>
    })
}
