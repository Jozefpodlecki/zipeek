use crate::button::{ButtonVariant, IconButton};
use yew::prelude::*;
use yew_icons::IconData;

#[derive(Properties, PartialEq)]
pub struct SearchActionControlsProps {
    pub has_value: bool,
    pub on_paste: Callback<MouseEvent>,
    pub on_clear: Callback<MouseEvent>,
}

#[function_component(SearchActionControls)]
pub fn search_action_controls(props: &SearchActionControlsProps) -> Html {
    html! {
        <>
            <IconButton
                title="Paste from clipboard"
                label="Paste from clipboard"
                variant={ButtonVariant::SearchAction}
                on_click={props.on_paste.clone()}
                icon={IconData::LUCIDE_CLIPBOARD}
            />
            if props.has_value {
                <IconButton
                    title="Clear search"
                    label="Clear search"
                    variant={ButtonVariant::SearchAction}
                    on_click={props.on_clear.clone()}
                    icon={IconData::LUCIDE_X}
                />
            }
        </>
    }
}
