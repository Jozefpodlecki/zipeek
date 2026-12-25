use std::rc::Rc;
use zipeek_ui::button::Button;
use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_docs::DocumentEntry;

use zipeek_docs::*;

use super::super::navigation::doc_route;
use crate::app::Route;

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
            <Button
                key={domain.clone()}
                on_click={on_open}
                class="group flex min-h-20 items-center justify-between rounded-xl border border-line bg-raised p-5 text-left font-semibold transition-colors hover:border-accent hover:bg-surface focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            >
                {domain}
                <Icon
                    data={IconData::LUCIDE_ARROW_RIGHT}
                    width="18px"
                    height="18px"
                />
            </Button>
        }
    }).collect::<Html>();
    html! {
        <div class="space-y-6">
            <p class="max-w-2xl text-base text-muted">
                {"Start with the learner guide, local development instructions or the documentation index. Browse by topic or search for a specific article."}
            </p>
            <ResponsiveGrid style={GridStyle::TwoColumns}>
                <Link<Route> to={doc_route("getting-started/README.md")} classes="flex flex-col gap-2 rounded-xl border border-accent/50 bg-raised p-5 text-ink no-underline hover:border-accent">
                    <span class="text-xs font-semibold uppercase tracking-wide text-accent">{"Start here"}</span>
                    <strong class="text-lg">{"Using Zipeek"}</strong>
                    <span class={Typography::BodyMuted.class()}>{"Find words, organise collections and practise with the app."}</span>
                </Link<Route>>
                <Link<Route> to={doc_route("getting-started/local-development.md")} classes="flex flex-col gap-2 rounded-xl border border-line bg-raised p-5 text-ink no-underline hover:border-accent">
                    <span class="text-xs font-semibold uppercase tracking-wide text-muted">{"Developers"}</span>
                    <strong class="text-lg">{"Run from source"}</strong>
                    <span class={Typography::BodyMuted.class()}>{"Install prerequisites and start the browser or desktop application."}</span>
                </Link<Route>>
            </ResponsiveGrid>
            <div class="flex flex-wrap gap-4 text-sm">
                <Link<Route> to={doc_route("README.md")} classes="text-accent underline">{"Documentation index"}</Link<Route>>
                <Link<Route> to={doc_route("build-deployment/commands.md")} classes="text-accent underline">{"Development commands"}</Link<Route>>
                <Link<Route> to={doc_route("architecture/crate-responsibilities.md")} classes="text-accent underline">{"Crate responsibilities"}</Link<Route>>
            </div>
            <h2 class={Typography::SectionTitle.class()}>{"Browse by topic"}</h2>
            <ResponsiveGrid style={GridStyle::TwoColumns}>{cards}</ResponsiveGrid>
        </div>
    }
}
