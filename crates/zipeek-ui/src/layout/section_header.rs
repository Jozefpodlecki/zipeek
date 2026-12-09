use crate::typography::Typography;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SectionHeaderProps {
    pub title: AttrValue,
    pub description: AttrValue,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(SectionHeader)]
pub fn section_header(props: &SectionHeaderProps) -> Html {
    html! {
        <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
                <h2 class={Typography::Heading.class()}>{&props.title}</h2>
                <p class="mt-1 text-xs text-muted">{&props.description}</p>
            </div>
            {for props.children.iter()}
        </div>
    }
}
