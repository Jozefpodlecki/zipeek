use crate::attributes::DataAttributes;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SwitchCardProps {
    pub label: AttrValue,
    pub description: AttrValue,
    pub checked: bool,
    pub on_toggle: Callback<MouseEvent>,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(SwitchCard)]
pub fn switch_card(props: &SwitchCardProps) -> Html {
    let track = classes!(
        "flex",
        "h-6",
        "w-11",
        "shrink-0",
        "items-center",
        "rounded-full",
        "p-1",
        "transition-colors",
        if props.checked {
            "bg-brand-action"
        } else {
            "bg-line"
        }
    );
    let thumb = classes!(
        "size-4",
        "rounded-full",
        "bg-white",
        "transition-transform",
        props.checked.then_some("translate-x-5")
    );
    props.data.apply(html! {
        <button type="button" role="switch" aria-checked={props.checked.to_string()} onclick={props.on_toggle.clone()}
            class="flex min-h-20 items-center justify-between gap-3 rounded-xl border border-line bg-raised p-4 text-left transition-colors hover:border-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action">
            <span class="space-y-1">
                <span class="block text-sm font-semibold text-ink">{&props.label}</span>
                <span class="block text-xs text-muted">{&props.description}</span>
            </span>
            <span aria-hidden="true" class={track}><span class={thumb}></span></span>
        </button>
    })
}
