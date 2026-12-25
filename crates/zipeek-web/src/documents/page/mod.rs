mod components;
mod explorer_state;
mod hooks;
mod model;
mod navigation;

use std::rc::Rc;
use zipeek_ui::button::Button;

use yew::prelude::*;
use yew_router::prelude::*;
use zipeek_docs::*;

use crate::app::Route;
use components::{DocsArticle, DocsExplorer, DocsTableOfContents};
use explorer_state::{ExplorerAction, ExplorerState};
use hooks::{LoadState, use_index};
use model::DocumentToc;
use navigation::{HeadingQuery, heading_target};

#[function_component(DocsPage)]
pub fn docs_page() -> Html {
    let route = use_route::<Route>();
    let target = use_location()
        .and_then(|location| location.query::<HeadingQuery>().ok())
        .and_then(heading_target);
    let current = match route {
        Some(Route::DocsArticle { file }) => Some(file.replace('~', "/")),
        _ => None,
    };
    let initial_current = current.clone();
    let explorer = use_reducer_eq(move || ExplorerState::new(initial_current.as_deref()));
    {
        let explorer = explorer.clone();
        use_effect_with(current.clone(), move |path| {
            explorer.dispatch(ExplorerAction::RouteChanged(path.clone()));
        });
    }
    let index = use_index(explorer.catalogue_request);
    let toc = use_state(|| None::<DocumentToc>);
    let entries = match &*index {
        LoadState::Ready(items) => items.clone(),
        _ => Rc::new(Vec::<DocumentEntry>::new()),
    };
    let on_browse = {
        let explorer = explorer.clone();
        Callback::from(move |category: String| {
            explorer.dispatch(ExplorerAction::BrowseCategory(category));
        })
    };
    let open_mobile = {
        let explorer = explorer.clone();
        Callback::from(move |_| explorer.dispatch(ExplorerAction::ToggleMobile))
    };
    let on_toc = {
        let toc = toc.clone();
        Callback::from(move |value| toc.set(Some(value)))
    };
    let headings: Vec<DocumentHeading> = toc
        .as_ref()
        .filter(|toc| Some(&toc.path) == current.as_ref())
        .map(|toc| toc.headings.clone())
        .unwrap_or_default();
    let wide_columns = if headings.is_empty() {
        "xl:grid-cols-[minmax(14rem,17rem)_minmax(0,1fr)]"
    } else {
        "xl:grid-cols-[minmax(14rem,17rem)_minmax(0,1fr)_minmax(11rem,14rem)]"
    };
    let layout_classes = classes!(
        "md:grid",
        "md:grid-cols-[minmax(14rem,17rem)_minmax(0,1fr)]",
        wide_columns,
    );
    let mobile_expanded = explorer.mobile_open.to_string();
    html! {
        <div
            data-component="docs-page"
            class="min-h-dvh bg-surface text-ink"
        >
            <header class="sticky top-0 z-30 flex items-center justify-between gap-4 border-b border-line bg-surface px-4 py-3 shadow-sm md:px-7">
                <div class="flex items-center gap-4">
                    <Link<Route>
                        to={Route::Home}
                        classes="inline-flex items-center gap-2 rounded-lg px-2 py-2 text-sm font-semibold text-ink no-underline hover:bg-raised"
                    >
                        <img
                            src="brand/logo.svg"
                            alt=""
                            class="h-7 w-7 rounded-md"
                        />
                        {"Zipeek"}
                    </Link<Route>>
                    <span
                        aria-hidden="true"
                        class="text-muted"
                    >{"/"}</span>
                    <Link<Route> to={Route::Docs} classes="text-sm font-semibold text-accent no-underline hover:underline">
                        {"Documentation"}
                    </Link<Route>>
                </div>
                <Button
                    class="rounded-lg border border-line px-3 py-2 text-sm md:hidden"
                    on_click={open_mobile}
                    expanded={mobile_expanded}
                    controls="docs-explorer"
                >
                    {"Browse documents"}
                </Button>
            </header>
            <div class={layout_classes}>
                <DocsExplorer
                    index={(*index).clone()}
                    current={current.clone()}
                    state={explorer}
                />
                <DocsArticle
                    {entries}
                    {current}
                    heading_target={target}
                    {on_browse}
                    {on_toc}
                />
                <DocsTableOfContents toc={headings} />
            </div>
        </div>
    }
}
