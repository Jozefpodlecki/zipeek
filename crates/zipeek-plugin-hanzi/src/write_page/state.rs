use zipeek_application::dictionary::VocabularySearchQuery;
use zipeek_services::dictionary::{LoadedWordSearch, VocabularySearchCursor, VocabularySearchPage};

pub const PAGE_SIZE: usize = 7;

use std::rc::Rc;

use yew::Reducible;
use zipeek_core::Word;
use zipeek_db::word_sets::WordSetId;
use zipeek_hanzi_writing::hanzi_characters;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VocabularyMode {
    Sets,
    Search,
}

impl VocabularyMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sets => "sets",
            Self::Search => "search",
        }
    }
}

#[derive(Clone, Default, PartialEq)]
pub enum DirectWordState {
    #[default]
    Idle,
    Loading,
    Ready,
    Unavailable(String),
    Failed(String),
}

impl DirectWordState {
    pub fn message(&self) -> String {
        match self {
            Self::Loading => "Loading selected word…".into(),
            Self::Unavailable(message) => message.clone(),
            _ => String::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct WriteHanziState {
    pub mode: VocabularyMode,
    pub selected_set: Option<WordSetId>,
    pub query: String,
    pub submitted: String,
    pub results_query: String,
    pub retry_generation: u64,
    pub results: Option<Result<Vec<Word>, String>>,
    pub request_cursor: Option<VocabularySearchCursor>,
    pub next_cursor: Option<VocabularySearchCursor>,
    pub loading: bool,
    pub pending_page: Option<usize>,
    pending_words: Option<Vec<Word>>,
    pub search_error: Option<String>,
    pub chosen: Option<Word>,
    pub suggestions_open: bool,
    vocabulary_open: bool,
    pub highlighted: usize,
    pub page: usize,
    pub character_index: usize,
    pub direct: DirectWordState,
}

impl WriteHanziState {
    pub fn with_mode(mode: VocabularyMode) -> Self {
        Self {
            mode,
            ..Self::default()
        }
    }

    pub fn vocabulary_open(&self) -> bool {
        self.chosen.is_none() || self.vocabulary_open
    }
}

impl Default for WriteHanziState {
    fn default() -> Self {
        Self {
            mode: VocabularyMode::Sets,
            selected_set: None,
            query: String::new(),
            submitted: String::new(),
            results_query: String::new(),
            retry_generation: 0,
            results: None,
            request_cursor: None,
            next_cursor: None,
            loading: false,
            pending_page: None,
            pending_words: None,
            search_error: None,
            chosen: None,
            suggestions_open: true,
            vocabulary_open: true,
            highlighted: 0,
            page: 0,
            character_index: 0,
            direct: DirectWordState::Idle,
        }
    }
}

pub enum WriteHanziAction {
    SwitchMode(VocabularyMode),
    WordSetsEmpty,
    SelectSet(WordSetId),
    QueryChanged(String),
    SubmitSearch(String),
    RetrySearch,
    InvalidateSearch,
    RefreshSearch,
    HistoryChanged,
    SearchLoading,
    SearchLoaded {
        mode: VocabularyMode,
        selected_set: Option<WordSetId>,
        submitted: String,
        cursor: Option<VocabularySearchCursor>,
        generation: u64,
        result: Result<VocabularySearchPage, String>,
    },
    OpenSuggestions,
    CloseSuggestions,
    MoveHighlight(i32),
    GoToPage(usize),
    ChooseWord(Word),
    ToggleVocabulary,
    SelectCharacter(usize),
    DirectLoading,
    DirectLoaded(Result<Option<Word>, String>),
}

impl Reducible for WriteHanziState {
    type Action = WriteHanziAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            WriteHanziAction::SwitchMode(mode) => {
                next.request_cursor = None;
                next.next_cursor = None;
                next.loading = false;
                next.pending_page = None;
                next.pending_words = None;
                next.search_error = None;
                if next.mode != mode {
                    next.mode = mode;
                    next.highlighted = 0;
                    next.page = 0;
                    next.results = None;
                    next.chosen = None;
                    next.vocabulary_open = true;
                    next.suggestions_open = true;
                }
            }
            WriteHanziAction::WordSetsEmpty => {
                if next.mode == VocabularyMode::Sets {
                    next.mode = VocabularyMode::Search;
                    next.selected_set = None;
                    next.highlighted = 0;
                    next.page = 0;
                    next.results = None;
                    next.suggestions_open = true;
                }
            }
            WriteHanziAction::SelectSet(index) => {
                if next.selected_set.as_ref() != Some(&index) {
                    next.selected_set = Some(index);
                    next.highlighted = 0;
                    next.page = 0;
                    next.results = None;
                    next.chosen = None;
                    next.vocabulary_open = true;
                    next.suggestions_open = true;
                }
            }
            WriteHanziAction::QueryChanged(query) => {
                if next.query != query {
                    let changed = next.query.trim() != query.trim();
                    next.query = query;
                    next.suggestions_open = true;
                    if changed {
                        next.request_cursor = None;
                        next.next_cursor = None;
                        next.loading = false;
                        next.pending_page = None;
                        next.pending_words = None;
                        next.search_error = None;
                        next.highlighted = 0;
                        next.page = 0;
                        if next.mode == VocabularyMode::Search {
                            if next.query.trim().is_empty() {
                                next.submitted.clear();
                                next.results = Some(Ok(Vec::new()));
                            } else {
                                if next.query.trim() == next.submitted {
                                    next.retry_generation = next.retry_generation.wrapping_add(1);
                                }
                            }
                        }
                    }
                }
            }
            WriteHanziAction::SubmitSearch(query) => {
                if next.submitted != query {
                    next.submitted = query;
                    next.loading = true;
                }
            }
            WriteHanziAction::InvalidateSearch => {
                next.results = None;
                next.search_error = None;
                next.request_cursor = None;
                next.next_cursor = None;
                next.pending_page = None;
                next.pending_words = None;
                next.retry_generation = next.retry_generation.wrapping_add(1);
                next.loading = true;
            }
            WriteHanziAction::RetrySearch
            | WriteHanziAction::RefreshSearch
            | WriteHanziAction::HistoryChanged => {
                if matches!(action, WriteHanziAction::HistoryChanged)
                    && (next.mode != VocabularyMode::Search
                        || next.query.trim() != next.submitted
                        || !VocabularySearchQuery::parse(&next.submitted)
                            .is_ok_and(|query| query.mistakes))
                {
                    return self;
                }
                if matches!(action, WriteHanziAction::RefreshSearch)
                    && next.submitted != next.query.trim()
                {
                    next.submitted = next.query.trim().to_owned();
                    next.page = 0;
                }
                next.request_cursor = None;
                next.next_cursor = None;
                next.loading = false;
                next.pending_page = None;
                next.pending_words = None;
                next.search_error = None;
                next.retry_generation = next.retry_generation.wrapping_add(1);
                next.loading = true;
            }
            WriteHanziAction::SearchLoading => {
                next.loading = true;
                next.search_error = None;
            }
            WriteHanziAction::SearchLoaded {
                mode,
                selected_set,
                submitted,
                cursor,
                generation,
                result,
            } => {
                if next.retry_generation != generation
                    || next.mode != mode
                    || next.selected_set != selected_set
                    || next.request_cursor != cursor
                    || next.submitted != submitted
                    || (mode == VocabularyMode::Search && next.query.trim() != submitted)
                {
                    return Rc::new(next);
                }
                if mode == VocabularyMode::Sets && next.chosen.is_none() {
                    if let Ok(words) = &result {
                        if let Some(first) = words.words.first() {
                            if !hanzi_characters(&first.simplified).is_empty() {
                                next.chosen = Some(first.clone());
                                next.character_index = 0;
                            }
                        }
                    }
                }
                next.loading = false;
                match result {
                    Ok(page) => {
                        next.search_error = None;
                        next.next_cursor = page.next;
                        let mut words = if cursor.is_some() {
                            next.pending_words.take().unwrap_or_else(|| {
                                next.results
                                    .as_ref()
                                    .and_then(|result| result.as_ref().ok())
                                    .cloned()
                                    .unwrap_or_default()
                            })
                        } else {
                            Vec::new()
                        };
                        for word in page.words {
                            if !words.iter().any(|existing| existing.id == word.id) {
                                words.push(word);
                            }
                        }
                        let target = next.pending_page.unwrap_or(next.page);
                        if words.len() < target.saturating_add(1).saturating_mul(PAGE_SIZE)
                            && next.next_cursor.is_some()
                        {
                            next.pending_words = Some(words);
                            next.pending_page = Some(target);
                            next.request_cursor = next.next_cursor.clone();
                            next.loading = true;
                        } else {
                            next.page =
                                target.min(words.len().div_ceil(PAGE_SIZE).saturating_sub(1));
                            next.pending_page = None;
                            next.pending_words = None;
                            next.highlighted = 0;
                            next.results_query = submitted;
                            next.results = Some(Ok(words));
                        }
                    }
                    Err(error) => {
                        next.pending_page = None;
                        next.pending_words = None;
                        if matches!(next.results, Some(Ok(_))) {
                            next.search_error = Some(error);
                        } else {
                            next.results = Some(Err(error));
                        }
                    }
                }
            }
            WriteHanziAction::OpenSuggestions => next.suggestions_open = true,
            WriteHanziAction::CloseSuggestions => {
                next.suggestions_open = false;
            }
            WriteHanziAction::MoveHighlight(delta) => {
                let length = next
                    .results
                    .as_ref()
                    .and_then(|result| result.as_ref().ok())
                    .map(|words| {
                        if next.mode == VocabularyMode::Sets && !next.query.trim().is_empty() {
                            let search = LoadedWordSearch::new(&next.query);
                            words.iter().filter(|word| search.matches(word)).count()
                        } else {
                            words.len()
                        }
                    })
                    .unwrap_or(0)
                    .saturating_sub(next.page.saturating_mul(PAGE_SIZE))
                    .min(PAGE_SIZE);
                if length > 0 {
                    next.highlighted =
                        (next.highlighted as i32 + delta).rem_euclid(length as i32) as usize;
                    next.suggestions_open = true;
                }
            }
            WriteHanziAction::GoToPage(page) => {
                if next.loading {
                    return self;
                }
                let count = next
                    .results
                    .as_ref()
                    .and_then(|result| result.as_ref().ok())
                    .map_or(0, Vec::len);
                if next.next_cursor.is_some()
                    && count < page.saturating_add(1).saturating_mul(PAGE_SIZE)
                {
                    next.pending_page = Some(page);
                    next.request_cursor = next.next_cursor.clone();
                    next.retry_generation = next.retry_generation.wrapping_add(1);
                    next.loading = true;
                } else {
                    next.page = page;
                    next.highlighted = 0;
                }
            }
            WriteHanziAction::ToggleVocabulary => {
                if next.chosen.is_some() {
                    next.vocabulary_open = !next.vocabulary_open;
                    if next.vocabulary_open {
                        next.suggestions_open = true;
                    }
                }
            }
            WriteHanziAction::ChooseWord(word) => {
                next.vocabulary_open = false;
                next.chosen = Some(word);
                next.character_index = 0;
                next.suggestions_open = true;
            }
            WriteHanziAction::SelectCharacter(index) => {
                if let Some(word) = &next.chosen {
                    if index < hanzi_characters(&word.simplified).len() {
                        next.character_index = index;
                    }
                }
            }
            WriteHanziAction::DirectLoading => {
                next.direct = DirectWordState::Loading;
                next.chosen = None;
                next.vocabulary_open = true;
            }
            WriteHanziAction::DirectLoaded(result) => match result {
                Ok(Some(word)) if !hanzi_characters(&word.simplified).is_empty() => {
                    next.chosen = Some(word);
                    next.character_index = 0;
                    next.suggestions_open = true;
                    next.direct = DirectWordState::Ready;
                    next.vocabulary_open = false;
                }
                Ok(Some(_)) => {
                    next.direct = DirectWordState::Unavailable(
                        "The requested entry has no supported Hanzi characters.".into(),
                    )
                }
                Ok(None) => {
                    next.direct = DirectWordState::Unavailable(
                        "The requested dictionary word was not found.".into(),
                    )
                }
                Err(error) => {
                    next.direct = DirectWordState::Failed(error);
                }
            },
        }
        Rc::new(next)
    }
}
