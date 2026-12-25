use super::*;
use crate::attributes::DataAttributes;
use crate::feedback::*;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct BusyButtonProps {
    pub pending: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub variant: ButtonVariant,
    pub on_click: Callback<MouseEvent>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub data: DataAttributes,
    pub children: Children,
}

#[function_component(BusyButton)]
pub fn busy_button(props: &BusyButtonProps) -> Html {
    html! {
        <Button
            variant={props.variant}
            class={props.class.clone()}
            on_click={props.on_click.clone()}
            disabled={props.disabled}
            title={props.title.clone()}
            label={props.label.clone()}
            data={props.data.clone()}
            busy={props.pending.then_some("true")}
        >
            if props.pending { <Spinner size={SpinnerSize::Small} /> } else { {for props.children.iter()} }
        </Button>
    }
}
