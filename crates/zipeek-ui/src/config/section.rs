use crate::typography::Typography;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ConfigSectionProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub description: AttrValue,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ConfigSection)]
pub fn config_section(props: &ConfigSectionProps) -> Html {
    html! {
        <fieldset class="space-y-2 min-w-0">
            <legend
                class="mb-2 text-sm font-semibold"
            >
                {&props.label}
            </legend>
            if !props.description.is_empty() { <p class={Typography::Caption.class()}>{&props.description}</p> }
            {for props.children.iter()}
        </fieldset>
    }
}
