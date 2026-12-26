use crate::dictionary;
use crate::dictionary::WordQueryService;
use crate::shared::request_lifecycle::use_request_scope;
use gloo::timers::callback::Timeout;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_application::speech::RecordingSearchPage;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use zipeek_services::speech::SpeechService;

#[derive(Clone, Default, PartialEq, Eq)]
struct Query {
    text: String,
    page: usize,
    revision: u64,
    debounce: bool,
}

enum QueryAction {
    Search(String),
    Page(usize),
    Retry,
}

impl Reducible for Query {
    type Action = QueryAction;
    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            QueryAction::Search(text) => {
                next.text = text;
                next.page = 0;
                next.debounce = true;
            }
            QueryAction::Page(page) => {
                next.page = page;
                next.debounce = false;
            }
            QueryAction::Retry => {
                next.revision = next.revision.wrapping_add(1);
                next.debounce = false;
            }
        }
        if *self == next { self } else { Rc::new(next) }
    }
}

#[derive(Clone, PartialEq)]
struct SearchResult {
    query: Query,
    speech: SpeechService,
    dictionary: WordQueryService,
    result: Result<RecordingSearchPage, String>,
}

pub(super) struct RecordingSearch {
    pub text: String,
    pub page: usize,
    pub result: Option<Result<RecordingSearchPage, String>>,
    pub change: Callback<String>,
    pub previous: Callback<MouseEvent>,
    pub next: Callback<MouseEvent>,
    pub retry: Callback<MouseEvent>,
}

#[hook]
pub(super) fn use_recording_search() -> RecordingSearch {
    let speech = use_speech_service();
    let dictionary = dictionary::use_word_query_service();
    let query = use_reducer_eq(Query::default);
    let response = use_state_eq(|| None::<SearchResult>);
    let requests = use_request_scope();
    let search_scope = dictionary::use_dictionary_search_scope();
    {
        let response = response.clone();
        use_effect_with(
            ((*query).clone(), speech.clone(), dictionary.clone()),
            move |(query, speech, dictionary)| {
                let ticket = requests.begin();
                response.set(None);
                let operation =
                    (!query.text.trim().is_empty()).then(|| search_scope.begin(dictionary));
                let timeout = if let Some(operation) = &operation {
                    let query = query.clone();
                    let debounce = query.debounce;
                    let speech = speech.clone();
                    let dictionary = operation.queries();
                    let run = move || {
                        spawn_local(async move {
                            let result = speech
                                .search_recordings(&dictionary, &query.text, query.page)
                                .await;
                            if ticket.complete() {
                                response.set(Some(SearchResult {
                                    query,
                                    speech,
                                    dictionary,
                                    result,
                                }));
                            }
                        })
                    };
                    if debounce {
                        Some(Timeout::new(250, run))
                    } else {
                        run();
                        None
                    }
                } else {
                    None
                };
                move || {
                    requests.invalidate();
                    drop(timeout);
                    drop(operation);
                }
            },
        );
    }
    let change = {
        let query = query.clone();
        Callback::from(move |text: String| query.dispatch(QueryAction::Search(text)))
    };
    let previous = {
        let query = query.clone();
        Callback::from(move |_| query.dispatch(QueryAction::Page(query.page.saturating_sub(1))))
    };
    let next = {
        let query = query.clone();
        Callback::from(move |_| query.dispatch(QueryAction::Page(query.page.saturating_add(1))))
    };
    let retry = {
        let query = query.clone();
        Callback::from(move |_| query.dispatch(QueryAction::Retry))
    };
    let result = response
        .as_ref()
        .filter(|result| {
            result.query == *query && result.speech == speech && result.dictionary == dictionary
        })
        .map(|result| result.result.clone());
    RecordingSearch {
        text: query.text.clone(),
        page: query.page,
        result,
        change,
        previous,
        next,
        retry,
    }
}
