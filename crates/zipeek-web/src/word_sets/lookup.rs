use std::{cell::Cell, rc::Rc};

use gloo::timers::callback::Timeout;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::word_sets::MAX_WORDS;
use zipeek_hanzi_writing::is_hanzi_character;

use crate::dictionary::{BrowseField, BrowsePage, BrowseSearch, use_word_query_service};
use crate::shared::ui::{SearchActions, Spinner};
use crate::speech::ListenButton;

use super::{UserWordSet, use_word_sets};

const PAGE_SIZE: u32 = 5;
const DEBOUNCE_MS: u32 = 250;
const QUERY_LIMIT: usize = 128;

#[derive(Clone, Default, PartialEq, Eq)]
struct LookupRequest {
    text: String,
    offset: u32,
    revision: u64,
}

enum LookupAction {
    Search(String),
    Page(u32),
    Retry,
}

impl Reducible for LookupRequest {
    type Action = LookupAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            LookupAction::Search(text) => {
                next.text = text.chars().take(QUERY_LIMIT).collect();
                next.offset = 0;
            }
            LookupAction::Page(offset) => next.offset = offset,
            LookupAction::Retry => {
                next.revision = next.revision.wrapping_add(1);
                return Rc::new(next);
            }
        }
        if next == *self {
            self
        } else {
            next.revision = next.revision.wrapping_add(1);
            Rc::new(next)
        }
    }
}

#[derive(Clone, PartialEq)]
struct LookupResponse {
    request: LookupRequest,
    page: Result<BrowsePage, String>,
}

#[derive(Properties, PartialEq)]
pub struct WordSetLookupProps {
    pub set: UserWordSet,
}

#[function_component(WordSetLookup)]
pub fn word_set_lookup(props: &WordSetLookupProps) -> Html {
    let sets = use_word_sets();
    let words = use_word_query_service();
    let request = use_reducer_eq(LookupRequest::default);
    let response = use_state_eq(|| None::<LookupResponse>);
    let input = use_node_ref();
    {
        let response = response.clone();
        use_effect_with((words, (*request).clone()), move |(words, request)| {
            let active = Rc::new(Cell::new(true));
            let timeout = if request.text.trim().is_empty() {
                None
            } else {
                let words = words.clone();
                let request = request.clone();
                let active = active.clone();
                Some(Timeout::new(DEBOUNCE_MS, move || {
                    spawn_local(async move {
                        let text = request.text.trim().to_owned();
                        let field = if text.chars().any(is_hanzi_character) {
                            BrowseField::Hanzi
                        } else {
                            BrowseField::All
                        };
                        let page = words.browse_search(&BrowseSearch {
                            text,
                            field,
                            offset: request.offset,
                            limit: PAGE_SIZE,
                            ..Default::default()
                        }).await.map_err(|error| error.to_string());
                        if active.get() {
                            response.set(Some(LookupResponse { request, page }));
                        }
                    });
                }))
            };
            move || { active.set(false); drop(timeout); }
        });
    }
    let on_change = {
        let request = request.clone();
        Callback::from(move |text: String| request.dispatch(LookupAction::Search(text)))
    };
    let oninput = on_change.reform(|event: InputEvent| {
        event.target_unchecked_into::<HtmlInputElement>().value()
    });
    let previous = {
        let request = request.clone();
        Callback::from(move |_| request.dispatch(LookupAction::Page(request.offset.saturating_sub(PAGE_SIZE))))
    };
    let next = {
        let request = request.clone();
        Callback::from(move |_| request.dispatch(LookupAction::Page(request.offset.saturating_add(PAGE_SIZE))))
    };
    let retry = {
        let request = request.clone();
        Callback::from(move |_| request.dispatch(LookupAction::Retry))
    };
    let current = response.as_ref().filter(|result| result.request == *request);
    let action_class = "grid size-9 shrink-0 place-items-center rounded-lg border border-line text-accent hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40";
    html! {
        <section class="mb-3 space-y-2" data-word-set-lookup="" aria-label="Find dictionary words to add">
            <div class="flex items-center gap-2 rounded-lg border border-line bg-raised px-2 focus-within:border-accent/60">
                <Icon data={IconData::LUCIDE_SEARCH} width="17px" height="17px" />
                <input ref={input.clone()} type="text" data-word-set-lookup-input="" aria-label="Find words to add" placeholder="Find words to add: Hanzi, Pinyin or meaning" maxlength="128" autocomplete="off" class="min-h-11 min-w-0 flex-1 bg-transparent text-sm outline-none" value={request.text.clone()} {oninput} />
                <SearchActions value={request.text.clone()} {input} {on_change} />
            </div>
            if !request.text.trim().is_empty() {
                {match current.map(|result| &result.page) {
                    None => html! { <div role="status" aria-label="Searching dictionary" class="grid place-items-center py-3"><Spinner /></div> },
                    Some(Err(error)) => html! {
                        <div class="flex items-center gap-2 text-sm text-danger" role="alert">
                            <span class="flex-1">{error}</span>
                            <button type="button" class={action_class} title="Retry lookup" aria-label="Retry lookup" onclick={retry}><Icon data={IconData::LUCIDE_REFRESH_CW} width="18px" height="18px" /></button>
                        </div>
                    },
                    Some(Ok(page)) if page.total == 0 => html! {
                        <p class="py-2 text-sm text-muted" role="status">{"No dictionary matches. Unverified words cannot be added."}</p>
                    },
                    Some(Ok(page)) => {
                        let pages = page.total.div_ceil(PAGE_SIZE);
                        let number = request.offset / PAGE_SIZE + 1;
                        html! {
                            <div class="rounded-lg border border-line bg-surface p-2">
                                <ul class="divide-y divide-line" aria-label="Dictionary matches">
                                    {for page.words.iter().map(|entry| {
                                        let word = &entry.word;
                                        let id = word.id;
                                        let included = props.set.word_ids.binary_search(&id.as_i32()).is_ok();
                                        let full = props.set.word_ids.len() >= MAX_WORDS;
                                        let sets = sets.clone();
                                        let set = props.set.id.clone();
                                        let busy = sets.busy();
                                        let add = Callback::from(move |_| sets.set_membership(set.clone(), id, true));
                                        let label = if included { "Already in set" } else if full { "Word Set is full" } else { "Add to Word Set" };
                                        html! {
                                            <li key={id.as_i32()} data-word-set-lookup-result={id.to_string()} class="flex items-center gap-2 py-2">
                                                <div class="min-w-0 flex-1">
                                                    <div class="flex flex-wrap items-baseline gap-x-2">
                                                        <strong lang="zh-Hans" class="text-lg">{&word.simplified}</strong>
                                                        <span class="text-sm text-accent">{&word.pinyin}</span>
                                                        if let Some(traditional) = word.traditional.as_ref().filter(|value| *value != &word.simplified) {
                                                            <span lang="zh-Hant" class="text-xs text-muted">{traditional}</span>
                                                        }
                                                    </div>
                                                    <p class="text-sm text-muted">{word.english.as_deref().unwrap_or("Meaning unavailable").replace('|', " · ")}</p>
                                                </div>
                                                <ListenButton hanzi={word.simplified.clone()} pinyin={Some(AttrValue::from(word.pinyin.clone()))} compact={true} />
                                                <button type="button" data-word-set-lookup-add={id.to_string()} class={action_class} title={label} aria-label={format!("{label}: {}", word.simplified)} disabled={included || full || busy} onclick={add}>
                                                    <Icon data={if included { IconData::LUCIDE_CHECK } else { IconData::LUCIDE_PLUS }} width="18px" height="18px" />
                                                </button>
                                            </li>
                                        }
                                    })}
                                </ul>
                                if pages > 1 {
                                    <nav aria-label="Dictionary lookup pages" class="flex items-center justify-center gap-3 pt-2 text-sm text-muted">
                                        <button type="button" class={action_class} title="Previous page" aria-label="Previous dictionary page" disabled={number <= 1} onclick={previous}><Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="18px" height="18px" /></button>
                                        <span data-word-set-lookup-page="" class="tabular-nums" aria-live="polite">{format!("{number} / {pages}")}</span>
                                        <button type="button" class={action_class} title="Next page" aria-label="Next dictionary page" disabled={number >= pages} onclick={next}><Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="18px" height="18px" /></button>
                                    </nav>
                                }
                            </div>
                        }
                    }
                }}
            }
        </section>
    }
}
