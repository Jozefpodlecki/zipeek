use yew::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConfigLayout {
    Segments,
    Cards,
    List,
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
        ConfigLayout::List => "grid min-w-0 gap-2",
    };
    html! {
        <div {class}>
            {for props.children.iter()}
        </div>
    }
}
