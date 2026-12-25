use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_docs::DocumentEntry;

use super::super::navigation::doc_route;
use crate::app::Route;

#[derive(Properties, PartialEq)]
pub struct ArticleNavigationProps {
    pub previous: Option<DocumentEntry>,
    pub next: Option<DocumentEntry>,
}

#[function_component(ArticleNavigation)]
pub fn article_navigation(props: &ArticleNavigationProps) -> Html {
    let previous = props
        .previous
        .as_ref()
        .map(|entry| reading_link(entry, false))
        .unwrap_or_default();
    let next = props
        .next
        .as_ref()
        .map(|entry| reading_link(entry, true))
        .unwrap_or_default();
    html! {
        <nav
            aria-label="Document reading order"
            class="mt-12 grid grid-cols-1 gap-3 border-t border-line pt-6 sm:grid-cols-2"
        >
            <div>{previous}</div>
            <div>{next}</div>
        </nav>
    }
}

fn reading_link(entry: &DocumentEntry, next: bool) -> Html {
    let label = if next {
        "Next article"
    } else {
        "Previous article"
    };
    let icon = if next {
        IconData::LUCIDE_ARROW_RIGHT
    } else {
        IconData::LUCIDE_ARROW_LEFT
    };
    let link_classes = classes!(
        "group",
        "flex",
        "items-center",
        "gap-3",
        "rounded-lg",
        "border",
        "border-line",
        "bg-surface",
        "px-4",
        "py-3",
        "text-sm",
        "no-underline",
        "transition-colors",
        "hover:border-accent",
        "hover:bg-raised",
        next.then_some("flex-row-reverse"),
    );
    let text_classes = classes!("min-w-0", "flex-1", next.then_some("text-right"));
    html! {
        <Link<Route> to={doc_route(&entry.path)} classes={link_classes}>
            <Icon
                data={icon}
                width="18px"
                height="18px"
            />
            <span class={text_classes}>
                <span class="block text-xs text-muted">{label}</span>
                <span class="mt-1 block truncate font-semibold">{&entry.title}</span>
            </span>
        </Link<Route>>
    }
}
