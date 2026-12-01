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
            <legend class="text-sm font-semibold">{&props.label}</legend>
            if !props.description.is_empty() { <p class="text-xs text-muted">{&props.description}</p> }
            {for props.children.iter()}
        </fieldset>
    }
}

#[derive(Properties, PartialEq)]
pub struct ConfigFieldProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ConfigField)]
pub fn config_field(props: &ConfigFieldProps) -> Html {
    html! { <label class="block space-y-2 text-sm font-semibold text-ink"><span>{&props.label}</span>{for props.children.iter()}</label> }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConfigLayout {
    Segments,
    Cards,
}

#[derive(Properties, PartialEq)]
pub struct ConfigOptionGroupProps {
    pub layout: ConfigLayout,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ConfigOptionGroup)]
pub fn config_option_group(props: &ConfigOptionGroupProps) -> Html {
    let class = match props.layout {
        ConfigLayout::Segments => "config-segments",
        ConfigLayout::Cards => "config-options",
    };
    html! { <div {class}>{for props.children.iter()}</div> }
}
