use crate::button::IconButton;
use yew::prelude::*;
use yew_icons::IconData;

#[derive(Properties, PartialEq)]
pub struct PageStepperProps {
    pub button_class: Classes,
    pub previous_disabled: bool,
    pub next_disabled: bool,
    pub on_previous: Callback<MouseEvent>,
    pub on_next: Callback<MouseEvent>,
    #[prop_or(AttrValue::from("Previous page"))]
    pub previous_label: AttrValue,
    #[prop_or(AttrValue::from("Next page"))]
    pub next_label: AttrValue,
    pub children: Children,
}

#[function_component(PageStepper)]
pub fn page_stepper(props: &PageStepperProps) -> Html {
    html! {
        <>
            <IconButton
                class={props.button_class.clone()}
                title="Previous page"
                label={props.previous_label.clone()}
                disabled={props.previous_disabled}
                on_click={props.on_previous.clone()}
                icon={IconData::LUCIDE_CHEVRON_LEFT}
                width="18px"
                height="18px"
            />
            {for props.children.iter()}
            <IconButton
                class={props.button_class.clone()}
                title="Next page"
                label={props.next_label.clone()}
                disabled={props.next_disabled}
                on_click={props.on_next.clone()}
                icon={IconData::LUCIDE_CHEVRON_RIGHT}
                width="18px"
                height="18px"
            />
        </>
    }
}
