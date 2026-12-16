use super::{Button, ButtonVariant};
use crate::attributes::DataAttributes;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct CopyButtonProps {
    pub label: AttrValue,
    pub on_copy: Callback<()>,
    #[prop_or_default]
    pub data: DataAttributes,
    #[prop_or_default]
    pub disabled: bool,
}

#[function_component(CopyButton)]
pub fn copy_button(props: &CopyButtonProps) -> Html {
    let on_click = props.on_copy.reform(|_: MouseEvent| ());
    html! {
        <Button
            class="inline-flex min-h-11 w-full items-center justify-center gap-2 max-lg:min-h-12"
            variant={ButtonVariant::CompactSecondary}
            label={props.label.clone()}
            disabled={props.disabled}
            data={props.data.clone()}
            {on_click}
        >
            <Icon
                data={IconData::LUCIDE_COPY}
                width="16px"
                height="16px"
            />
            {props.label.clone()}
        </Button>
    }
}
