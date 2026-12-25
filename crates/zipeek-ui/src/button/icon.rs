use super::*;
use crate::attributes::DataAttributes;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct IconButtonProps {
    pub icon: IconData,
    pub label: AttrValue,
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub variant: ButtonVariant,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub pressed: Option<AttrValue>,
    #[prop_or_default]
    pub expanded: Option<AttrValue>,
    #[prop_or_default]
    pub node_ref: NodeRef,
    #[prop_or(AttrValue::from("16px"))]
    pub width: AttrValue,
    #[prop_or(AttrValue::from("16px"))]
    pub height: AttrValue,
    #[prop_or_default]
    pub icon_class: Classes,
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
    pub on_click: Callback<MouseEvent>,
}

#[function_component(IconButton)]
pub fn icon_button(props: &IconButtonProps) -> Html {
    html! {
        <Button
            class={props.class.clone()}
            variant={props.variant}
            disabled={props.disabled}
            label={props.label.clone()}
            title={props.title.clone()}
            pressed={props.pressed.clone()}
            expanded={props.expanded.clone()}
            controls={props.controls.clone()}
            busy={props.busy.clone()}
            id={props.id.clone()}
            tabindex={props.tabindex.clone()}
            node_ref={props.node_ref.clone()}
            data={props.data.clone()}
            on_click={props.on_click.clone()}
        >
            <Icon
                data={props.icon}
                width={props.width.clone()}
                height={props.height.clone()}
                class={props.icon_class.clone()}
            />
        </Button>
    }
}
