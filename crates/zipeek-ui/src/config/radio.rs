use crate::attributes::DataAttributes;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct RadioCardProps {
    pub name: AttrValue,
    pub id: AttrValue,
    pub label: AttrValue,
    pub checked: bool,
    pub on_select: Callback<()>,
    #[prop_or_default]
    pub description: AttrValue,
    #[prop_or_default]
    pub compact: bool,
    #[prop_or_default]
    pub icon: Option<IconData>,
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or_default]
    pub show_check: bool,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(RadioCard)]
pub fn radio_card(props: &RadioCardProps) -> Html {
    let onchange = props.on_select.reform(|_: Event| ());
    html! {
        <label title={props.title.clone()} class={classes!("relative", "flex", "min-h-9", "cursor-theme-pointer", "gap-2.5", "rounded-lg", "border", "border-line", "bg-surface", "px-3", "py-1.5", "[overflow-wrap:anywhere]", "hover:bg-raised", "has-[:checked]:border-accent", "has-[:checked]:bg-accent-soft", "has-[:focus-visible]:outline-2", "has-[:focus-visible]:outline-offset-2", "has-[:focus-visible]:outline-accent", if props.compact { "min-w-11 flex-auto items-center justify-center text-center" } else { "items-start" })}>
            {props.data.apply(html! { <input type="radio" class="absolute inset-0 m-0 h-full w-full cursor-theme-pointer opacity-0" name={props.name.clone()} value={props.id.clone()} checked={props.checked} {onchange} /> })}
            if let Some(icon) = props.icon {
                <span aria-hidden="true" class="shrink-0 text-accent"><Icon data={icon} width="24px" height="24px" /></span>
            }
            <span class="min-w-0"><span class="block font-medium">{&props.label}</span>
                if !props.description.is_empty() { <span class="block text-xs text-muted">{&props.description}</span> }
            </span>
            if props.checked && props.show_check {
                <span aria-hidden="true" class="absolute right-1 top-1 text-accent"><Icon data={IconData::LUCIDE_CHECK} width="12px" height="12px" /></span>
            }
        </label>
    }
}
