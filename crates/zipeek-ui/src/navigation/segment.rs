use yew::prelude::*;
use crate::attributes::DataAttributes;
use crate::button::Button;

#[derive(Properties, PartialEq)]
pub struct SegmentProps {
    pub selected: bool,
    pub class: Classes,
    pub on_select: Callback<MouseEvent>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub data: DataAttributes,
    pub children: Children,
}

#[function_component(Segment)]
pub fn segment(props: &SegmentProps) -> Html {
    html! {
        <Button class={props.class.clone()} pressed={props.selected.to_string()}
            disabled={props.disabled} data={props.data.clone()} on_click={props.on_select.clone()}>
            {for props.children.iter()}
        </Button>
    }
}
