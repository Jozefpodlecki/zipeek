use std::rc::Rc;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_docs::DocumentEntry;

use super::super::model::{group_entries, ordered_categories};
use super::super::navigation::doc_route;
use crate::app::routing::Route;

#[derive(Properties, PartialEq)]
pub struct DocsLandingProps {
    pub entries: Rc<Vec<DocumentEntry>>,
    pub on_browse: Callback<String>,
}

#[function_component(DocsLanding)]
pub fn docs_landing(props: &DocsLandingProps) -> Html {
    let groups = group_entries(&props.entries);
    let categories = ordered_categories(&groups);
    let cards = categories.into_iter().map(|domain| {
        let domain_key = domain.clone();
        let on_browse = props.on_browse.clone();
        let on_open = Callback::from(move |_| on_browse.emit(domain_key.clone()));
        html! {
            <button
                key={domain.clone()}
                type="button"
                onclick={on_open}
                class="group flex min-h-20 items-center justify-between rounded-xl border border-line bg-raised p-5 text-left font-semibold transition-colors hover:border-accent hover:bg-surface focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            >
                {domain}
                <Icon data={IconData::LUCIDE_ARROW_RIGHT} width="18px" height="18px" />
            </button>
        }
    }).collect::<Html>();
    html! {
        <div class="space-y-6">
            <p class="max-w-2xl text-base text-muted">
                {"Start with the project overview, then explore the architecture and development guides."}
            </p>
            <div class="grid gap-3 sm:grid-cols-2">
                <Link<Route> to={doc_route("README.md")} classes="flex flex-col gap-2 rounded-xl border border-accent/50 bg-raised p-5 text-ink no-underline hover:border-accent">
                    <span class="text-xs font-semibold uppercase tracking-wide text-accent">{"Start here"}</span>
                    <strong class="text-lg">{"Project overview"}</strong>
                    <span class="text-sm text-muted">{"What Zipeek does, where to start, and how the docs are organised."}</span>
                </Link<Route>>
                <Link<Route> to={doc_route("architecture/architecture.md")} classes="flex flex-col gap-2 rounded-xl border border-line bg-raised p-5 text-ink no-underline hover:border-accent">
                    <span class="text-xs font-semibold uppercase tracking-wide text-muted">{"Next"}</span>
                    <strong class="text-lg">{"Architecture"}</strong>
                    <span class="text-sm text-muted">{"Understand the workspace, services and runtime boundaries."}</span>
                </Link<Route>>
            </div>
            <h2 class="text-lg font-semibold">{"Browse by topic"}</h2>
            <div class="grid gap-3 sm:grid-cols-2">{cards}</div>
        </div>
    }
}
