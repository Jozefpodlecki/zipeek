use wasm_bindgen::JsCast;
use web_sys::Element;
use yew::prelude::*;
use zipeek_application::dictionary::VocabularySearchQuery;
use zipeek_core::Word;
use zipeek_plugin_web::presentation::InlineError;
use zipeek_services::dictionary::LoadedWordSearch;
use zipeek_ui::input::OptionList;
use zipeek_ui::typography::Typography;

use super::{pagination::PaginationControls, result_row::ResultRow, state::*};

#[derive(Properties, PartialEq)]
pub struct VocabularyResultsProps {
    pub results: Option<Result<Vec<Word>, String>>,
    pub mode: VocabularyMode,
    pub query: String,
    pub submitted: String,
    pub selected: Option<Word>,
    pub expanded: bool,
    pub highlighted: usize,
    pub page: usize,
    pub on_page: Callback<usize>,
    pub on_select: Callback<Word>,
    pub on_open: Callback<MouseEvent>,
    pub on_retry: Callback<MouseEvent>,
    pub has_more: bool,
    pub loading: bool,
    pub stale: bool,
    pub search_error: Option<String>,
}

pub fn visible_words(
    results: &Option<Result<Vec<Word>, String>>,
    mode: VocabularyMode,
    query: &str,
) -> Vec<Word> {
    let Some(Ok(words)) = results else {
        return Vec::new();
    };

    if mode != VocabularyMode::Sets || query.trim().is_empty() {
        return words.clone();
    }
    let search = LoadedWordSearch::new(query);
    let mut matches: Vec<Word> = words
        .iter()
        .filter(|word| search.matches(word))
        .cloned()
        .collect();
    search.rank(&mut matches);
    matches
}

#[function_component(VocabularyResults)]
pub fn vocabulary_results(props: &VocabularyResultsProps) -> Html {
    if !props.expanded {
        return Html::default();
    }

    let matches = visible_words(&props.results, props.mode, &props.query);

    let page_size = PAGE_SIZE;
    let total_matches = matches.len();

    let page_count = total_matches.div_ceil(page_size);
    let page = props.page.min(page_count.saturating_sub(1));
    let page_start = page.saturating_mul(page_size);
    let page_words: Vec<_> = matches.iter().skip(page_start).take(page_size).collect();
    let on_choose = {
        let on_select = props.on_select.clone();
        let visible_page: Vec<Word> = page_words.iter().map(|word| (**word).clone()).collect();
        Callback::from(move |event: MouseEvent| {
            let Some(target) = event
                .target()
                .and_then(|target| target.dyn_into::<Element>().ok())
            else {
                return;
            };
            let Ok(Some(button)) = target.closest("button[data-word-id]") else {
                return;
            };
            let Some(id) = button
                .get_attribute("data-word-id")
                .and_then(|id| id.parse::<i32>().ok())
            else {
                return;
            };
            if let Some(word) = visible_page.iter().find(|word| word.id.as_i32() == id) {
                on_select.emit(word.clone());
            }
        })
    };

    let refresh_error = props.search_error.as_ref().map(|error| html! {
        <InlineError message="Search refresh unavailable" description={Some(AttrValue::from(error.clone()))}
            code="VOCABULARY_SEARCH" details={error.clone()} on_retry={Some(props.on_retry.clone())} />
    }).unwrap_or_default();

    match &props.results {
        None => Html::default(),

        Some(Err(error)) => html! {
            <InlineError
                message="Search unavailable"
                description={Some(AttrValue::from(error.clone()))}
                code="VOCABULARY_SEARCH"
                details={error.clone()}
                on_retry={Some(props.on_retry.clone())}
            />
        },

        Some(Ok(_))
            if matches.is_empty()
                && props.mode == VocabularyMode::Search
                && props.query.trim().is_empty() =>
        {
            Html::default()
        }
        Some(Ok(_)) if matches.is_empty() => {
            let message = if props.loading {
                "Updating results..."
            } else if props.search_error.is_some() {
                "The previous search had no matches."
            } else if props.mode == VocabularyMode::Sets {
                if props.query.trim().is_empty() {
                    "This set is empty."
                } else {
                    "No matches."
                }
            } else if props.has_more {
                "No matches in the loaded history yet. More saved mistakes are available."
            } else if VocabularySearchQuery::parse(&props.submitted)
                .is_ok_and(|query| query.mistakes)
            {
                "No saved mistakes match these filters."
            } else if props.query.trim().is_empty() {
                ""
            } else {
                "No matching dictionary entries found."
            };

            html! {
                <div class="space-y-2">
                    {refresh_error}
                    <p class={Typography::BodyMuted.class()} role="status">{message}</p>

                </div>
            }
        }

        Some(Ok(_)) => html! {
            <div
                class="min-h-0 flex-1 flex flex-col gap-2"
                aria-label="Available Chinese words"
                aria-busy={props.loading.to_string()}
            >

                {refresh_error}
                <span role="status" class="text-xs text-muted min-h-4">
                    {if props.loading { "Updating results..." } else if props.stale { "Showing previous results." } else { "" }}
                </span>
                <OptionList
                    id="write-hanzi-suggestions"
                    label="Vocabulary suggestions"
                    class="min-h-0 flex-1 space-y-1 overflow-y-auto overscroll-contain"
                    on_click={on_choose}
                >
                    {for page_words.iter().enumerate().map(|(index, word)| {
                        let selected = props.selected.as_ref().is_some_and(|choice| choice.id == word.id);
                        let active = props.selected.is_none() && index == props.highlighted;
                        html! {
                            <ResultRow
                                key={word.id.as_i32()}
                                word={(**word).clone()}
                                {selected}
                                {active}
                            />
                        }
                    })}
                </OptionList>
                <PaginationControls
                    page={page}
                    {page_count}
                    has_more={props.has_more}
                    loading={props.loading}
                    on_change={props.on_page.clone()}
                />
            </div>
        },
    }
}
