use crate::shared::ui::InlineError;
use wasm_bindgen::JsCast;
use yew::prelude::*;
use zipeek_core::Word;

use super::{
    pagination::PaginationControls,
    ranking,
    result_row::ResultRow,
    state::{PAGE_SIZE, VocabularyMode},
};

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
}

pub fn visible_words(
    results: &Option<Result<Vec<Word>, String>>,
    mode: VocabularyMode,
    query: &str,
) -> Vec<Word> {
    let Some(Ok(words)) = results else {
        return Vec::new();
    };

    let mut matches: Vec<Word> = if mode == VocabularyMode::Sets && !query.trim().is_empty() {
        words
            .iter()
            .filter(|word| ranking::score(word, query) > 0)
            .cloned()
            .collect()
    } else {
        words.clone()
    };

    if !query.trim().is_empty() {
        ranking::rank(&mut matches, query);
    }

    matches
}

#[function_component(VocabularyResults)]
pub fn vocabulary_results(props: &VocabularyResultsProps) -> Html {
    if !props.expanded {
        return Html::default();
    }
    if props.mode == VocabularyMode::Search && props.query.trim() != props.submitted.trim() {
        return html! {
            <p role="status" class="text-sm text-muted">
                {"Searching…"}
            </p>
        };
    }

    let matches = visible_words(&props.results, props.mode, &props.query);

    let page_size = PAGE_SIZE;
    let total_matches = props
        .results
        .as_ref()
        .and_then(|result| result.as_ref().ok())
        .map(|words| {
            if props.mode == VocabularyMode::Sets && !props.query.trim().is_empty() {
                words
                    .iter()
                    .filter(|word| ranking::score(word, &props.query) > 0)
                    .count()
            } else {
                words.len()
            }
        })
        .unwrap_or(0);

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
                .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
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

    match &props.results {
        None => html! {
            <p role="status" class="text-sm text-muted">
                {"Loading vocabulary…"}
            </p>
        },

        Some(Err(error)) => html! {
            <InlineError
                message="Dictionary search unavailable"
                description={Some(AttrValue::from("Vocabulary could not be loaded. Try again; your selected writing exercise is unchanged."))}
                code="DICTIONARY_LOOKUP"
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
            let message = if props.mode == VocabularyMode::Sets {
                if props.query.trim().is_empty() {
                    "This set is empty."
                } else {
                    "No matches."
                }
            } else if props.query.trim().is_empty() {
                ""
            } else {
                "No matching dictionary entries found."
            };

            html! {
                <p class="text-sm text-muted" role="status">
                    {message}
                </p>
            }
        }

        Some(Ok(_)) => html! {
            <div
                class="min-h-0 flex-1 flex flex-col gap-2"
                aria-label="Available Chinese words"
            >

                <ul
                    id="write-hanzi-suggestions"
                    role="listbox"
                    aria-label="Vocabulary suggestions"
                    class="min-h-0 flex-1 space-y-1 overflow-y-auto overscroll-contain"
                    onclick={on_choose}
                >
                    {for page_words.iter().enumerate().map(|(index, word)| {
                        let selected = props.selected.as_ref().is_some_and(|choice| choice.id == word.id);
                        let active = props.selected.is_none() && index == props.highlighted;
                        html! {
                            <ResultRow key={word.id.as_i32()} word={(**word).clone()} {selected} {active} />
                        }
                    })}
                </ul>
                <PaginationControls page={page} {page_count} on_change={props.on_page.clone()} />
            </div>
        },
    }
}
