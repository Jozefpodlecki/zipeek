use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct EmptyStateProps {
    pub title: AttrValue,
    pub message: AttrValue,
}

#[function_component(EmptyState)]
pub fn empty_state(props: &EmptyStateProps) -> Html {
    html! {
        <div
            role="status"
            class="flex min-h-40 flex-col items-center justify-center gap-2 px-4 py-6 text-center text-muted"
        >
            <Icon
                data={IconData::LUCIDE_SEARCH}
                width="32px"
                height="32px"
            />
            <p class="font-semibold text-ink">{props.title.clone()}</p>
            <p class="text-sm">{props.message.clone()}</p>
        </div>
    }
}
