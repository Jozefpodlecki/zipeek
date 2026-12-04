use super::{TargetWord, display_meaning};
use crate::dictionary::use_word_query_service;
use crate::platform::browser::use_browser_document;
use gloo::{events::EventListener, timers::callback::Timeout};
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Element, HtmlInputElement, Node};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::Word;

const SUGGESTION_LIMIT: u32 = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
enum SearchResult {
    Idle,
    Pending,
    Ready(Vec<Word>),
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct VocabularySearch {
    query: String,
    open: bool,
    result: SearchResult,
    active: usize,
}

impl Default for VocabularySearch {
    fn default() -> Self {
        Self {
            query: String::new(),
            open: false,
            result: SearchResult::Idle,
            active: 0,
        }
    }
}

enum SearchAction {
    Input(String),
    Open,
    Dismiss,
    Resolve(String, Result<Vec<Word>, String>),
    Move(i32),
    Select,
}

impl Reducible for VocabularySearch {
    type Action = SearchAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            SearchAction::Input(query) => {
                if next.query != query {
                    next.query = query;
                    next.active = 0;
                    next.result = if next.query.trim().is_empty() {
                        SearchResult::Idle
                    } else {
                        SearchResult::Pending
                    };
                }
                next.open = !next.query.trim().is_empty();
            }
            SearchAction::Open => next.open = !next.query.trim().is_empty(),
            SearchAction::Dismiss => next.open = false,
            SearchAction::Resolve(query, result) if next.query == query => {
                next.result = match result {
                    Ok(items) => SearchResult::Ready(items),
                    Err(error) => SearchResult::Failed(error),
                };
                next.active = 0;
            }
            SearchAction::Resolve(..) => return self,
            SearchAction::Move(delta) => {
                let was_open = next.open;
                next.open = !next.query.trim().is_empty();
                if !was_open {
                    next.active = 0;
                } else if let SearchResult::Ready(items) = &next.result {
                    next.active = next.active.saturating_add_signed(delta as isize)
                        .min(items.len().saturating_sub(1));
                }
            }
            SearchAction::Select => next = Self::default(),
        }
        Rc::new(next)
    }
}

#[derive(Properties, PartialEq)]
pub struct VocabularyPickerProps {
    pub busy: bool,
    pub on_target: Callback<TargetWord>,
}

#[function_component(VocabularyPicker)]
pub fn vocabulary_picker(props: &VocabularyPickerProps) -> Html {
    let words = use_word_query_service();
    let document = use_browser_document();
    let root = use_node_ref();
    let state = use_reducer_eq(VocabularySearch::default);
    {
        let dispatch = state.dispatcher();
        use_effect_with(state.query.clone(), move |query| {
            let live = Rc::new(Cell::new(true));
            let pending = live.clone();
            let query = query.clone();
            let timer = (!query.trim().is_empty()).then(|| {
                Timeout::new(200, move || {
                    spawn_local(async move {
                        let result = words.suggest_words(query.trim(), SUGGESTION_LIMIT)
                            .await.map_err(|error| error.to_string());
                        if pending.get() {
                            dispatch.dispatch(SearchAction::Resolve(query, result));
                        }
                    });
                })
            });
            move || {
                live.set(false);
                drop(timer);
            }
        });
    }
    {
        let root = root.clone();
        let dispatch = state.dispatcher();
        use_effect_with(state.open, move |open| {
            let listener = (*open).then(|| EventListener::new(&document, "pointerdown", move |event| {
                let inside = root.cast::<Element>().zip(event.target().and_then(|target| target.dyn_into::<Node>().ok()))
                    .is_some_and(|(element, target)| element.contains(Some(&target)));
                if !inside {
                    dispatch.dispatch(SearchAction::Dismiss);
                }
            }));
            move || drop(listener)
        });
    }
    let oninput = {
        let dispatch = state.dispatcher();
        Callback::from(move |event: InputEvent| dispatch.dispatch(SearchAction::Input(event.target_unchecked_into::<HtmlInputElement>().value())))
    };
    let onfocus = {
        let dispatch = state.dispatcher();
        Callback::from(move |_: FocusEvent| dispatch.dispatch(SearchAction::Open))
    };
    let onclick = {
        let dispatch = state.dispatcher();
        Callback::from(move |_: MouseEvent| dispatch.dispatch(SearchAction::Open))
    };
    let select = {
        let dispatch = state.dispatcher();
        let on_target = props.on_target.clone();
        Callback::from(move |word: Word| {
            on_target.emit(TargetWord::from(word));
            dispatch.dispatch(SearchAction::Select);
        })
    };
    let onkeydown = {
        let state = state.clone();
        let select = select.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.is_composing() { return; }
            match event.key().as_str() {
                "Escape" => {
                    event.prevent_default();
                    state.dispatch(SearchAction::Dismiss);
                }
                "Tab" => state.dispatch(SearchAction::Dismiss),
                "ArrowDown" | "ArrowUp" => {
                    event.prevent_default();
                    state.dispatch(SearchAction::Move(if event.key() == "ArrowDown" { 1 } else { -1 }));
                }
                "Enter" if state.open => {
                    event.prevent_default();
                    if let SearchResult::Ready(items) = &state.result {
                        if let Some(word) = items.get(state.active) { select.emit(word.clone()); }
                    }
                }
                _ => {}
            }
        })
    };
    let pending = matches!(&state.result, SearchResult::Pending);
    let open = state.open && !props.busy && !pending;
    let active_id = match &state.result {
        SearchResult::Ready(items) if open => items.get(state.active).map(|word| format!("sentence-word-{}", word.id)),
        _ => None,
    };
    html! {
        <div ref={root} class="relative">
            <div class="flex items-center gap-2 rounded-lg border border-line bg-raised px-3 focus-within:border-accent">
                <Icon data={IconData::LUCIDE_SEARCH} width="17px" />
                <input id="sentence-vocabulary" type="search" maxlength="128" autocomplete="off" role="combobox"
                    aria-label="Search target vocabulary" aria-autocomplete="list" aria-expanded={open.to_string()}
                    aria-controls="sentence-vocabulary-options" aria-activedescendant={active_id}
                    value={state.query.clone()} {oninput} {onfocus} {onclick} {onkeydown} disabled={props.busy}
                    placeholder="Search target vocabulary" class="min-h-10 min-w-0 flex-1 bg-transparent text-sm" />
                if pending && state.open && !props.busy {
                    <span role="status" aria-label="Searching vocabulary"><Icon data={IconData::LUCIDE_REFRESH_CW} width="16px" class="animate-spin motion-reduce:animate-none" /></span>
                }
            </div>
            <div data-sentence-vocabulary-popup="" data-open={open.to_string()} aria-hidden={(!open).to_string()}
                class="suggestion-popup absolute z-30 top-full mt-1 max-h-[min(22rem,50dvh)] w-full overflow-y-auto rounded-lg border border-line bg-canvas p-1 shadow-lg">
                <div id="sentence-vocabulary-options" role="listbox" aria-label="Matching vocabulary" aria-busy={pending.to_string()}>
                    {match &state.result {
                        SearchResult::Idle | SearchResult::Pending => Html::default(),
                        SearchResult::Failed(error) => html! { <p role="alert" class="p-2 text-sm">{error}</p> },
                        SearchResult::Ready(items) if items.is_empty() => html! { <p class="p-2 text-sm text-muted">{"No matching vocabulary"}</p> },
                        SearchResult::Ready(items) => html! { {for items.iter().enumerate().map(|(index, word)| {
                            let onclick = select.reform({ let word = word.clone(); move |_: MouseEvent| word.clone() });
                            html! {
                                <button type="button" role="option" id={format!("sentence-word-{}", word.id)} key={word.id.to_string()} aria-selected={(index == state.active).to_string()} tabindex="-1" disabled={!open} {onclick}
                                    class="block w-full rounded-md p-2 text-left hover:bg-raised aria-selected:bg-accent-soft">
                                    <span class="font-semibold" lang="zh-Hans">{&word.simplified}</span><span class="ml-2 text-sm text-muted">{&word.pinyin}</span>
                                    <span class="block text-xs text-muted">{display_meaning(word.english.as_deref().unwrap_or_default())}</span>
                                </button>
                            }
                        })} },
                    }}
                </div>
            </div>
        </div>
    }
}
