use crate::attributes::DataAttributes;
use crate::button::Button;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct FilterChipProps {
    pub label: AttrValue,
    pub on_remove: Callback<MouseEvent>,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(FilterChip)]
pub fn filter_chip(props: &FilterChipProps) -> Html {
    html! {
        <Button
            class="shrink-0 rounded-full border border-accent bg-accent-soft px-3 py-1.5 text-xs font-semibold text-accent"
            label={format!("Remove {}", props.label)}
            on_click={props.on_remove.clone()}
            data={props.data.clone()}
        >
            <>{format!("{} ×", props.label)}</>
        </Button>
    }
}
