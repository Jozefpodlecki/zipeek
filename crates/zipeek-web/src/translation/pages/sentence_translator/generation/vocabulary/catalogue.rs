use super::super::model::*;
use super::card::VocabularyCard;
use super::state::*;
use crate::dictionary::*;
use gloo::timers::callback::Timeout;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_application::practice::MAX_SENTENCE_TARGETS;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::input::SearchField;
use zipeek_ui::layout::GridStyle;

const SUGGESTION_LIMIT: u32 = 20;

#[derive(Properties, PartialEq)]
pub struct VocabularyCatalogueProps {
    pub vocabulary: TargetVocabulary,
    pub busy: bool,
    pub on_target: Callback<TargetWord>,
}

#[function_component(VocabularyCatalogue)]
pub fn vocabulary_catalogue(props: &VocabularyCatalogueProps) -> Html {
    let words = use_word_query_service();
    let search_scope = use_dictionary_search_scope();
    let state = use_reducer_eq(VocabularySearch::default);
    {
        let dispatch = state.dispatcher();
        use_effect_with(
            (words.clone(), state.query.clone(), state.revision),
            move |(words, query, revision)| {
                let live = Rc::new(Cell::new(true));
                let pending = live.clone();
                let query = query.clone();
                let revision = *revision;
                let operation = (!query.trim().is_empty()).then(|| search_scope.begin(words));
                let timer = operation.as_ref().map(|operation| {
                    let words = operation.queries();
                    Timeout::new(200, move || {
                        spawn_local(async move {
                            let result = words
                                .suggest_words(query.trim(), SUGGESTION_LIMIT)
                                .await
                                .map_err(|error| error.to_string());
                            if pending.get() {
                                dispatch.dispatch(SearchAction::Resolve(revision, result));
                            }
                        });
                    })
                });
                move || {
                    live.set(false);
                    drop(timer);
                    drop(operation);
                }
            },
        );
    }
    let oninput = {
        let dispatch = state.dispatcher();
        Callback::from(move |event: InputEvent| {
            dispatch.dispatch(SearchAction::Input(
                event.target_unchecked_into::<HtmlInputElement>().value(),
            ))
        })
    };
    let retry = {
        let dispatch = state.dispatcher();
        Callback::from(move |_: MouseEvent| dispatch.dispatch(SearchAction::Retry))
    };
    let results = match &state.result {
        SearchResult::Idle => {
            html! {
                <p class="p-3 text-sm text-muted">
                    {"Search the dictionary to select target vocabulary."}
                </p>
            }
        }
        SearchResult::Pending => {
            html! {
                <span
                    role="status"
                    aria-label="Searching vocabulary"
                    class="inline-flex p-3"
                >
                    <Icon
                        data={IconData::LUCIDE_REFRESH_CW}
                        width="18px"
                        class="animate-spin motion-reduce:animate-none"
                    />
                </span>
            }
        }
        SearchResult::Failed(error) => {
            html! {
                <div
                    role="alert"
                    class="flex items-center gap-2 p-3 text-sm"
                >
                    <span class="flex-1">
                        {error}
                    </span>
                    <Button
                        on_click={retry}
                        label="Retry vocabulary search"
                        title="Retry vocabulary search"
                    >
                        <Icon
                            data={IconData::LUCIDE_REFRESH_CW}
                            width="18px"
                        />
                    </Button>
                </div>
            }
        }
        SearchResult::Ready(items) if items.is_empty() => {
            html! { <p class="p-3 text-sm text-muted">{"No matching vocabulary"}</p> }
        }
        SearchResult::Ready(items) => html! {
            <div class={GridStyle::Catalogue.class()}>
                {for items.iter().map(|word| html! {
                    <VocabularyCard
                        key={word.id.to_string()}
                        word={word.clone()}
                        selected={props.vocabulary.contains(&TargetWord::from(word.clone()))}
                        busy={props.busy || !props.vocabulary.can_select(&TargetWord::from(word.clone()))}
                        on_select={props.on_target.clone()}
                    />
                })}
            </div>
        },
    };
    html! {
        <section
            class="space-y-2"
            aria-label="Vocabulary selection"
        >
            <div class="flex flex-wrap items-center gap-1">
                {for props.vocabulary.words().iter().map(|word| {
                    let target = word.clone();
                    let onclick = props.on_target.reform(move |_: MouseEvent| target.clone());
                    html! {
                        <Button
                            key={word.hanzi.clone()}
                            disabled={props.busy}
                            on_click={onclick}
                            label={format!("Remove target vocabulary {}", word.hanzi)}
                            title={display_meaning(&word.meaning)}
                            class="inline-flex items-center gap-1 rounded-md bg-accent-soft px-2 py-1 text-sm focus-visible:outline-accent"
                            data={DataAttributes::default().with("data-sentence-selected-word", word.hanzi.clone())}
                        >
                            <span lang="zh-Hans">{&word.hanzi}</span><Icon data={IconData::LUCIDE_X} width="14px" />
                        </Button>
                    }
                })}
                <span
                    class="ml-auto text-xs text-muted"
                    title="Maximum target vocabulary per sentence"
                >{format!("{} / {}", props.vocabulary.words().len(), MAX_SENTENCE_TARGETS)}</span>
            </div>
            <div class="flex items-center gap-2 rounded-lg border border-line bg-raised px-3 focus-within:border-accent">
                <Icon
                    data={IconData::LUCIDE_SEARCH}
                    width="17px"
                />
                <SearchField
                    id="sentence-vocabulary"
                    maxlength="128"
                    autocomplete="off"
                    label="Search target vocabulary"
                    value={state.query.clone()}
                    on_input={oninput}
                    disabled={props.busy}
                    placeholder="Search target vocabulary"
                    class="min-h-10 min-w-0 flex-1 bg-transparent text-sm"
                />
            </div>
            <div
                data-sentence-vocabulary-results=""
                class="max-h-[min(28rem,48dvh)] overflow-y-auto p-1"
                aria-label="Matching vocabulary"
            >
                {results}
            </div>
        </section>
    }
}
