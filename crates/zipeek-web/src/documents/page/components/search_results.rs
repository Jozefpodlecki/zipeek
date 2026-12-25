use std::rc::Rc;
use zipeek_ui::button::*;

use yew::prelude::*;
use zipeek_docs::*;

use super::super::hooks::LoadState;
use zipeek_docs::rank_search_entries;
use super::document_link::DocumentLink;

#[derive(Properties, PartialEq)]
pub struct SearchResultsProps {
    pub entries: Rc<Vec<DocumentEntry>>,
    pub query: String,
    pub current: Option<String>,
    pub index: LoadState<Rc<SearchIndex>>,
    pub on_retry: Callback<MouseEvent>,
}

#[function_component(SearchResults)]
pub fn search_results(props: &SearchResultsProps) -> Html {
    let results = use_memo(
        (
            props.entries.clone(),
            props.query.clone(),
            props.index.clone(),
        ),
        |(entries, query, index)| {
            let scores = match index {
                LoadState::Ready(index) => index.search(query),
                _ => Default::default(),
            };
            rank_search_entries(entries, query, &scores)
        },
    );
    let status = match &props.index {
        LoadState::Loading => "Loading search".to_owned(),
        LoadState::Error(_) => "Full-text search unavailable. Showing title matches.".to_owned(),
        LoadState::Ready(_) if results.is_empty() => "No matching documents".to_owned(),
        LoadState::Ready(_) if results.len() == 1 => "1 matching document".to_owned(),
        LoadState::Ready(_) => format!("{} matching documents", results.len()),
    };
    html! {
        <section
            aria-label="Documentation search results"
            class="space-y-2"
        >
            <p
                class="px-2 text-xs text-muted"
                role="status"
            >{status}</p>
            if let LoadState::Error(_) = &props.index {
                <Button
                    variant={ButtonVariant::TextAction}
                    on_click={props.on_retry.clone()}
                >
                    {"Retry search"}
                </Button>
            }
            <div class="space-y-1">
                {for results.iter().map(|entry| html! {
                    <DocumentLink
                        key={entry.path.clone()}
                        entry={entry.clone()}
                        selected={props.current.as_ref() == Some(&entry.path)}
                    />
                })}
            </div>
        </section>
    }
}
