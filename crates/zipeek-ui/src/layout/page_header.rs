use crate::typography::Typography;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PageHeaderProps {
    pub title: AttrValue,
    #[prop_or_default]
    pub description: Option<AttrValue>,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(PageHeader)]
pub fn page_header(props: &PageHeaderProps) -> Html {
    html! {
        <header class="flex items-center justify-between gap-3">
            if let Some(description) = &props.description {
                <div class="space-y-1">
                    <h1 class={Typography::PageTitleCompact.class()}>{&props.title}</h1>
                    <p class={Typography::BodyMuted.class()}>{description}</p>
                </div>
            } else {
                <h1 class={Typography::PageTitleCompact.class()}>{&props.title}</h1>
            }
            {for props.children.iter()}
        </header>
    }
}
