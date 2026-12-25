use std::rc::Rc;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::input::SearchField;
use zipeek_ui::typography::Typography;

use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_docs::DocumentEntry;

use super::super::explorer_state::*;
use super::super::hooks::*;
use super::document_tree::DocumentTree;
use super::search_results::SearchResults;

#[derive(Properties, PartialEq)]
pub struct ExplorerProps {
    pub index: LoadState<Rc<Vec<DocumentEntry>>>,
    pub current: Option<String>,
    pub state: UseReducerHandle<ExplorerState>,
}

#[function_component(DocsExplorer)]
pub fn docs_explorer(props: &ExplorerProps) -> Html {
    let state = &props.state;
    let search_index = use_search_index(state.search_request);
    let on_input = {
        let state = state.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            state.dispatch(ExplorerAction::QueryChanged(input.value()));
        })
    };
    let on_retry = {
        let state = state.clone();
        Callback::from(move |_| state.dispatch(ExplorerAction::RetrySearch))
    };
    let on_catalogue_retry = {
        let state = state.clone();
        Callback::from(move |_| state.dispatch(ExplorerAction::RetryCatalogue))
    };
    let on_category_toggle = {
        let state = state.clone();
        Callback::from(move |category| state.dispatch(ExplorerAction::ToggleCategory(category)))
    };
    let on_topic_toggle = {
        let state = state.clone();
        Callback::from(move |key| state.dispatch(ExplorerAction::ToggleTopic(key)))
    };
    let content = match &props.index {
        LoadState::Loading => html! {
            <p
                class="px-2 text-sm text-muted"
                role="status"
            >{"Loading documentation"}</p>
        },
        LoadState::Error(_) => html! {
            <div class="space-y-2 px-2">
                <p
                    role="alert"
                    class={Typography::BodyMuted.class()}
                >{"Documentation could not be loaded."}</p>
                <Button
                    variant={ButtonVariant::TextAction}
                    on_click={on_catalogue_retry}
                >
                    {"Retry"}
                </Button>
            </div>
        },
        LoadState::Ready(entries) if state.query.trim().is_empty() => html! {
            <DocumentTree
                entries={entries.clone()}
                current={props.current.clone()}
                expanded_category={state.expanded_category.clone()}
                expanded_topics={state.expanded_topics.clone()}
                {on_category_toggle}
                {on_topic_toggle}
            />
        },
        LoadState::Ready(entries) => html! {
            <SearchResults
                entries={entries.clone()}
                query={state.query.clone()}
                current={props.current.clone()}
                index={(*search_index).clone()}
                {on_retry}
            />
        },
    };
    let aside_classes = classes!(
        "border-r",
        "border-line",
        "bg-surface",
        "md:sticky",
        "md:top-[4.5rem]",
        "md:h-[calc(100dvh-4.5rem)]",
        "md:overflow-y-auto",
        if state.mobile_open {
            "block"
        } else {
            "hidden md:block"
        },
    );
    html! {
        <aside
            id="docs-explorer"
            aria-label="Documentation explorer"
            class={aside_classes}
        >
            <div class="space-y-3 p-3 sm:p-4">
                <div class="relative">
                    <span
                        class="pointer-events-none absolute inset-y-0 left-3 flex items-center text-muted"
                        aria-hidden="true"
                    >
                        <Icon
                            data={IconData::LUCIDE_SEARCH}
                            width="16px"
                            height="16px"
                        />
                    </span>
                    <SearchField
                        label="Search documentation"
                        placeholder="Search documentation"
                        value={state.query.clone()}
                        on_input={on_input}
                        class="w-full min-h-11 appearance-none rounded-md border border-transparent bg-raised py-2 pl-10 pr-3 text-sm text-ink outline-none transition-colors placeholder:text-muted hover:bg-surface focus-visible:bg-surface focus-visible:ring-0 focus-visible:shadow-sm"
                        data={DataAttributes::default().with("data-docs-search", "")}
                    />
                </div>
                {content}
            </div>
        </aside>
    }
}
