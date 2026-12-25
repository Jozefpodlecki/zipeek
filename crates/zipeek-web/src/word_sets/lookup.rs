use std::{cell::Cell, rc::Rc};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::input::*;
use zipeek_ui::navigation::PageStepper;

use gloo::timers::callback::Timeout;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_application::personal_data::*;
use zipeek_db::word_sets::MAX_WORDS;
use zipeek_services::dictionary::DbError;
use zipeek_hanzi_writing::is_hanzi_character;

use crate::dictionary::*;
use zipeek_plugin_web::presentation::SearchActions;
use zipeek_core::*;

use super::*;

const DEBOUNCE_MS: u32 = 250;

#[derive(Clone, Default, PartialEq, Eq)]
pub struct LookupReducer(WordSetLookupRequest);

impl LookupReducer {
    pub fn request(&self) -> &WordSetLookupRequest {
        &self.0
    }
}

impl Reducible for LookupReducer {
    type Action = WordSetLookupAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = self.as_ref().clone();
        if next.0.apply(action) {
            Rc::new(next)
        } else {
            self
        }
    }
}

struct LookupResponse {
    source: WordQueryService,
    request: WordSetLookupRequest,
    page: Result<BrowsePage, DbError>,
}

#[derive(Properties, PartialEq)]
pub struct WordSetLookupProps {
    pub set: UserWordSet,
    pub request: UseReducerHandle<LookupReducer>,
    pub input: NodeRef,
    pub members: Rc<Vec<Word>>,
}

#[function_component(WordSetLookup)]
pub fn word_set_lookup(props: &WordSetLookupProps) -> Html {
    let sets = use_word_sets();
    let words = use_word_query_service();
    let search_scope = use_dictionary_search_scope();
    let request = props.request.clone();
    let response = use_state(|| None::<LookupResponse>);
    let input = props.input.clone();
    {
        let response = response.clone();
        use_effect_with((words.clone(), request.request().clone()), move |(words, request)| {
            let active = Rc::new(Cell::new(true));
            let operation = (!request.text().trim().is_empty()).then(|| search_scope.begin(words));
            let timeout = if let Some(operation) = &operation {
                let source = words.clone();
                let words = operation.queries();
                let request = request.clone();
                let active = active.clone();
                Some(Timeout::new(DEBOUNCE_MS, move || {
                    spawn_local(async move {
                        let text = request.text().trim().to_owned();
                        let field = if text.chars().any(is_hanzi_character) {
                            BrowseField::WrittenForm
                        } else {
                            BrowseField::All
                        };
                        let page = words
                            .browse_search(&BrowseSearch {
                                text,
                                field,
                                offset: request.offset(),
                                limit: WORD_SET_LOOKUP_PAGE_SIZE,
                                ..Default::default()
                            })
                            .await;
                        if active.get() {
                            response.set(Some(LookupResponse { source, request, page }));
                        }
                    });
                }))
            } else {
                None
            };
            move || {
                active.set(false);
                drop(timeout);
                drop(operation);
            }
        });
    }
    let on_change = {
        let request = request.clone();
        Callback::from(move |text: String| request.dispatch(WordSetLookupAction::Search(text)))
    };
    let previous = {
        let request = request.clone();
        let input = input.clone();
        Callback::from(move |_| {
            request.dispatch(WordSetLookupAction::Previous);
            focus_search(&input);
        })
    };
    let next = {
        let request = request.clone();
        let input = input.clone();
        Callback::from(move |_| {
            request.dispatch(WordSetLookupAction::Next);
            focus_search(&input);
        })
    };
    let retry = {
        let request = request.clone();
        let input = input.clone();
        Callback::from(move |_| {
            request.dispatch(WordSetLookupAction::Retry);
            focus_search(&input);
        })
    };
    let current = response
        .as_ref()
        .filter(|result| result.source == words && request.request().accepts(&result.request));
    let page = current.and_then(|result| result.page.as_ref().ok());
    let groups = request.request().group_suggestions(
        &props.set.word_ids,
        props.members.as_slice(),
        page.into_iter().flat_map(|page| page.words.iter().map(|entry| &entry.word)),
        8,
    );
    let busy = sets.busy();
    let full = props.set.word_ids.len() >= MAX_WORDS;
    let pending = sets.pending_membership(&props.set.id);
    let options: Vec<_> = groups.included.iter().map(|word| suggestion(word, true, false, pending))
        .chain(groups.available.iter().map(|word| suggestion(word, false, busy || full, pending)))
        .collect();
    let query = AttrValue::from(request.request().text().to_owned());
    let suggestions = match current.map(|result| &result.page) {
        None => AutocompleteOptions::Pending { query: query.clone(), options },
        Some(Err(error)) => AutocompleteOptions::Failed { query: query.clone(), options, message: error.to_string().into() },
        Some(Ok(_)) => AutocompleteOptions::Remote { query: query.clone(), options },
    };
    let on_select = {
        let sets = sets.clone();
        let set = props.set.id.clone();
        let available: Vec<WordId> = groups.available.iter().map(|word| word.id).collect();
        Callback::from(move |option: SelectOption| {
            if busy || full || option.disabled || sets.target().as_ref() != Some(&set) {
                return;
            }
            if let Some(id) = available.iter().copied().find(|id| id.to_string() == option.value.as_str()) {
                sets.set_membership(set.clone(), id, true);
            }
        })
    };
    let action_class = "grid size-9 max-sm:size-12 shrink-0 place-items-center rounded-lg border border-line text-accent hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-40";
    let has_query = !request.request().text().trim().is_empty();
    let total = response.as_ref()
        .filter(|result| result.source == words && result.request.text() == request.request().text())
        .and_then(|result| result.page.as_ref().ok()).map_or(0, |page| page.total);
    let pages = total.div_ceil(WORD_SET_LOOKUP_PAGE_SIZE);
    let number = request.request().offset() / WORD_SET_LOOKUP_PAGE_SIZE + 1;
    html! {
        <section
            class="mb-3 min-w-0 space-y-2"
            data-word-set-lookup=""
            aria-label="Find or add words"
        >
            if has_query && pages > 1 {
                <nav
                    aria-label="Dictionary lookup pages"
                    class="flex items-center justify-between gap-2 text-xs text-muted"
                >
                    <PageStepper
                        button_class={action_class}
                        previous_disabled={number <= 1 || current.is_none()}
                        next_disabled={number >= pages || current.is_none()}
                        previous_label="Previous dictionary page"
                        next_label="Next dictionary page"
                        on_previous={previous}
                        on_next={next}
                    >
                        <span
                            data-word-set-lookup-page=""
                            class="text-center tabular-nums"
                            aria-live="polite"
                        >{format!("Dictionary · {number} / {pages}")}</span>
                    </PageStepper>
                </nav>
            }
            <SearchFrame
                class="flex min-w-0 items-center gap-1 rounded-lg border border-line bg-raised px-2 focus-within:border-accent focus-within:ring-1 focus-within:ring-accent max-lg:[&_button]:min-h-12 max-lg:[&_button]:min-w-12"
                show_icon={true}
            >
                <Autocomplete node_ref={Some(input.clone())} label="Find or add words" placeholder="Find or add words…"
                    maxlength="128" min_chars={1} style={FieldStyle::SearchInline} root_class="min-w-0 flex-1"
                    {query} {suggestions} on_query_change={on_change.reform(|value: AttrValue| value.to_string())} {on_select}
                    keep_open_on_select=true open_on_focus=true empty_text="No matching dictionary words"
                    data={DataAttributes::default().with("data-word-set-search", "").with("data-word-set-lookup-input", "")} />
                <SearchActions
                    value={request.request().text().to_owned()}
                    {input}
                    {on_change}
                />
            </SearchFrame>
            if busy {
                <p
                    class="text-xs text-muted"
                    role="status"
                >{"Saving collection changes…"}</p>
            } else if full {
                <p class="text-xs text-muted">{"This Word Set is full."}</p>
            }
            if has_query && current.is_some_and(|result| result.page.is_err()) {
                <div
                    class="flex items-center gap-2 text-xs text-danger"
                    role="alert"
                >
                    <span class="min-w-0 flex-1">{"Dictionary lookup failed. Existing words remain searchable."}</span>
                    <IconButton
                        class={action_class}
                        title="Retry lookup"
                        label="Retry lookup"
                        on_click={retry}
                        icon={IconData::LUCIDE_REFRESH_CW}
                    />
                </div>
            }
        </section>
    }
}

pub fn focus_search(input: &NodeRef) {
    if let Some(input) = input.cast::<HtmlInputElement>() {
        let _ = input.focus();
    }
}

fn suggestion(word: &Word, included: bool, unavailable: bool, pending: Option<(WordId, bool)>) -> SelectOption {
    let mut option = SelectOption::new(word.id, format!("{}  {}", word.simplified, word.pinyin));
    let meaning = word.english.as_deref().unwrap_or("Meaning unavailable").replace('|', " · ");
    option.description = Some(match pending {
        Some((id, true)) if id == word.id => format!("Adding… · {meaning}"),
        Some((id, false)) if id == word.id => format!("Removing… · {meaning}"),
        _ => meaning,
    }.into());
    option.group = Some(if included { "In this set" } else { "Add from dictionary" }.into());
    option.trailing_icon = Some(if included { IconData::LUCIDE_CHECK } else { IconData::LUCIDE_PLUS });
    option.disabled = included || unavailable;
    option
}
