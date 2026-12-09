use crate::input::Checkbox;
use yew::prelude::*;
use web_sys::HtmlInputElement;
use crate::attributes::DataAttributes;

#[derive(Properties, PartialEq)]
pub struct SwitchProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub description: AttrValue,
    pub checked: bool,
    pub on_change: Callback<bool>,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(Switch)]
pub fn switch(props: &SwitchProps) -> Html {
    let onchange = props
        .on_change
        .reform(|event: Event| event.target_unchecked_into::<HtmlInputElement>().checked());
    html! { <label class="flex min-h-9 cursor-theme-pointer items-center justify-between gap-4 rounded-lg border border-line px-2.5 py-1.5">
        <span class="min-w-0"><span class="block font-medium">{&props.label}</span>
        if !props.description.is_empty() { <span class="block text-xs text-muted">{&props.description}</span> }</span>
        <Checkbox
            checked={props.checked}
            on_change={onchange}
            class="relative h-[1.375rem] w-10 shrink-0 cursor-theme-pointer appearance-none rounded-full border border-line bg-raised after:absolute after:left-[.15rem] after:top-[.15rem] after:size-[.95rem] after:rounded-full after:bg-ink after:content-[''] checked:border-accent checked:bg-accent-soft checked:after:left-[1.2rem] checked:after:bg-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            as_switch={true}
            data={props.data.clone()}
        />
    </label> }
}
