use yew::prelude::*;

pub const CONFIG_CHOICE_CLASS: &str = "min-h-9 rounded-lg border border-line bg-surface px-2.5 py-1.5 [overflow-wrap:anywhere] hover:bg-raised aria-pressed:border-accent aria-pressed:bg-accent-soft aria-pressed:hover:bg-accent-soft disabled:cursor-theme-disabled disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent [&>span:first-child>svg]:shrink-0";
pub const CONFIG_INPUT_CLASS: &str = "block w-full min-h-9 rounded-lg border border-line bg-raised px-3 py-2 text-ink focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent";
pub const CONFIG_COMPACT_CLASS: &str = "min-w-9 flex-auto justify-center text-center";
pub const CONFIG_NAV_ITEM_CLASS: &str = "flex w-full min-h-9 items-center gap-2 rounded-lg border border-transparent px-2 py-1 text-left text-sm hover:bg-raised aria-selected:border-accent aria-selected:bg-accent-soft aria-selected:hover:bg-accent-soft [&_svg]:shrink-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent";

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
            <legend class="mb-2 text-sm font-semibold">{&props.label}</legend>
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
        ConfigLayout::Segments => {
            "flex flex-wrap gap-1.5 rounded-xl border border-line bg-raised p-1"
        }
        ConfigLayout::Cards => "grid grid-cols-[repeat(auto-fit,minmax(min(100%,9rem),1fr))] gap-2",
    };
    html! { <div {class}>{for props.children.iter()}</div> }
}
