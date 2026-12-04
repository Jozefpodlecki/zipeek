use js_sys::decode_uri_component;

use crate::dictionary::DictionaryEntrySummary;
use std::{collections::BTreeSet, rc::Rc};
use yew::Reducible;
use zipeek_core::HskLevel;

use crate::dictionary::BrowsePage;
use crate::dictionary::BrowseSearch;
use crate::dictionary::browse_failure::BrowseFailure;
use crate::dictionary::{BrowseEntryType, BrowseField};

pub const PAGE_SIZE: u32 = 5;

#[derive(Clone, PartialEq)]
pub enum SearchState {
    Loading,
    Ready,
    Failed(BrowseFailure),
}

#[derive(Clone, PartialEq)]
pub struct BrowseState {
    pub request: BrowseSearch,
    pub offset: u32,
    pub visible_offset: u32,
    pub visible_generation: Option<u64>,
    pub visible_words: Vec<DictionaryEntrySummary>,
    pub total: u32,
    pub status: SearchState,
    pub blocked: Option<String>,
    pub generation: u64,
    pub query_text: String,
    pub filters: BrowseFilters,
    pub word_set: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BrowseFilter {
    Field(BrowseField),
    EntryType(BrowseEntryType),
    ExpressionSubtype(String),
    Hsk(HskLevel),
    PartOfSpeech(String),
    Category(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrowseFilters {
    pub field: BrowseField,
    pub entry_type: BrowseEntryType,
    pub expression_subtype: Option<String>,
    pub hsk: Option<HskLevel>,
    pub part_of_speech: BTreeSet<String>,
    pub categories: BTreeSet<String>,
}

impl BrowseFilters {
    pub fn selected(&self) -> Vec<BrowseFilter> {
        let mut selected = Vec::new();
        if self.field != BrowseField::All {
            selected.push(BrowseFilter::Field(self.field));
        }
        if self.entry_type != BrowseEntryType::All {
            selected.push(BrowseFilter::EntryType(self.entry_type));
        }
        if let Some(value) = &self.expression_subtype {
            selected.push(BrowseFilter::ExpressionSubtype(value.clone()));
        }
        if let Some(level) = self.hsk {
            selected.push(BrowseFilter::Hsk(level));
        }
        selected.extend(
            self.part_of_speech
                .iter()
                .cloned()
                .map(BrowseFilter::PartOfSpeech),
        );
        selected.extend(self.categories.iter().cloned().map(BrowseFilter::Category));
        selected
    }

    fn add(&mut self, filter: BrowseFilter) {
        match filter {
            BrowseFilter::Field(value) => self.field = value,
            BrowseFilter::EntryType(value) => {
                self.entry_type = value;
                self.expression_subtype = None;
            }
            BrowseFilter::ExpressionSubtype(value) => {
                self.entry_type = BrowseEntryType::All;
                self.expression_subtype = Some(value);
            }
            BrowseFilter::Hsk(value) => self.hsk = Some(value),
            BrowseFilter::PartOfSpeech(value) => {
                self.part_of_speech.insert(value);
            }
            BrowseFilter::Category(value) => {
                self.categories.insert(value);
            }
        }
    }

    fn remove(&mut self, filter: BrowseFilter) {
        match filter {
            BrowseFilter::Field(_) => self.field = BrowseField::All,
            BrowseFilter::EntryType(_) => self.entry_type = BrowseEntryType::All,
            BrowseFilter::ExpressionSubtype(_) => self.expression_subtype = None,
            BrowseFilter::Hsk(_) => self.hsk = None,
            BrowseFilter::PartOfSpeech(value) => {
                self.part_of_speech.remove(&value);
            }
            BrowseFilter::Category(value) => {
                self.categories.remove(&value);
            }
        }
    }
}

pub enum BrowseInput {
    QueryText(String),
    AddFilter(BrowseFilter),
    RemoveFilter(BrowseFilter),
    WordSet(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    FirstPage,
    CurrentPage,
}

pub enum BrowseAction {
    SubmitSearch(SearchMode),
    OpenReference(String),
    Input(BrowseInput),
    Search(BrowseSearch),
    ClearFilters,
    First,
    Last,
    Previous,
    Next,
    SetChanged(Vec<i32>),
    Invalidate(String),
    Completed(u64, Result<BrowsePage, BrowseFailure>),
    Retry,
}

pub fn initial_dictionary_query(hash: &str) -> String {
    let Some((_, encoded)) = hash.split_once("?query=") else {
        return String::new();
    };
    let encoded = encoded.split('&').next().unwrap_or("");
    decode_uri_component(encoded)
        .ok()
        .map(String::from)
        .unwrap_or_default()
        .chars()
        .take(128)
        .collect()
}

impl BrowseState {
    pub fn from_search_query(query: &str) -> Self {
        let mut state = Self {
            query_text: query.chars().take(128).collect(),
            ..Self::default()
        };
        state.request = state.search_request(SearchMode::FirstPage);
        state
    }

    pub fn from_hash(hash: &str) -> Self {
        Self::from_search_query(&initial_dictionary_query(hash))
    }
    pub fn search_request(&self, mode: SearchMode) -> BrowseSearch {
        BrowseSearch {
            text: self.query_text.clone(),
            field: self.filters.field,
            entry_type: self.filters.entry_type,
            expression_subtype: self.filters.expression_subtype.clone(),
            hsk: self.filters.hsk,
            part_of_speech: self.filters.part_of_speech.iter().cloned().collect(),
            categories: self.filters.categories.iter().cloned().collect(),
            word_set: None,
            saved_word_ids: None,
            offset: match mode {
                SearchMode::FirstPage => 0,
                SearchMode::CurrentPage => self.offset,
            },
            limit: PAGE_SIZE,
        }
    }
}

impl Default for BrowseState {
    fn default() -> Self {
        Self {
            request: BrowseSearch {
                limit: PAGE_SIZE,
                ..Default::default()
            },
            offset: 0,
            visible_offset: 0,
            visible_generation: None,
            visible_words: Vec::new(),
            total: 0,
            status: SearchState::Loading,
            blocked: None,
            generation: 0,
            query_text: String::new(),
            filters: BrowseFilters::default(),
            word_set: String::new(),
        }
    }
}

impl Reducible for BrowseState {
    type Action = BrowseAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            BrowseAction::Input(input) => match input {
                BrowseInput::QueryText(value) => next.query_text = value,
                BrowseInput::AddFilter(value) => next.filters.add(value),
                BrowseInput::RemoveFilter(value) => next.filters.remove(value),
                BrowseInput::WordSet(value) => next.word_set = value,
            },
            BrowseAction::SubmitSearch(mode) => {
                let request = self.search_request(mode);
                next.offset = request.offset;
                next.request = request;
                next.blocked = None;
                next.status = SearchState::Loading;
                next.generation = next.generation.wrapping_add(1);
            }
            BrowseAction::OpenReference(target) => {
                next.query_text = target.clone();
                next.filters = BrowseFilters {
                    field: BrowseField::Hanzi,
                    ..Default::default()
                };
                next.word_set.clear();
                next.offset = 0;
                next.request = BrowseSearch {
                    text: target,
                    field: BrowseField::Hanzi,
                    limit: PAGE_SIZE,
                    ..Default::default()
                };
                next.blocked = None;
                next.status = SearchState::Loading;
                next.generation = next.generation.wrapping_add(1);
            }
            BrowseAction::Search(request) => {
                next.offset = request.offset;
                next.request = request;
                next.blocked = None;
                next.status = SearchState::Loading;
                next.generation = next.generation.wrapping_add(1);
            }
            BrowseAction::ClearFilters => {
                next.query_text.clear();
                next.filters = BrowseFilters::default();
                next.word_set.clear();
            }
            action @ (BrowseAction::First | BrowseAction::Last) => {
                if self.blocked.is_some() || !matches!(&self.status, SearchState::Ready) {
                    return self;
                }
                let offset = if matches!(action, BrowseAction::Last) {
                    self.total.saturating_sub(1) / PAGE_SIZE * PAGE_SIZE
                } else {
                    0
                };
                if offset == self.offset {
                    return self;
                }
                next.offset = offset;
                next.request.offset = offset;
                next.status = SearchState::Loading;
                next.generation = next.generation.wrapping_add(1);
            }
            BrowseAction::Previous => {
                if self.blocked.is_some()
                    || self.offset == 0
                    || !matches!(&self.status, SearchState::Ready)
                {
                    return self;
                }
                next.offset = self.offset.saturating_sub(PAGE_SIZE);
                next.request.offset = next.offset;
                next.status = SearchState::Loading;
                next.generation = next.generation.wrapping_add(1);
            }
            BrowseAction::Next => {
                if self.blocked.is_some()
                    || !matches!(&self.status, SearchState::Ready)
                    || self.offset.saturating_add(PAGE_SIZE) >= self.total
                {
                    return self;
                }
                next.offset = self.offset.saturating_add(PAGE_SIZE);
                next.request.offset = next.offset;
                next.status = SearchState::Loading;
                next.generation = next.generation.wrapping_add(1);
            }
            BrowseAction::SetChanged(ids) => {
                if self.request.saved_word_ids.is_none() {
                    return self;
                }
                next.request.saved_word_ids = Some(ids);
                next.offset = 0;
                next.request.offset = 0;
                next.status = SearchState::Loading;
                next.blocked = None;
                next.generation = next.generation.wrapping_add(1);
            }
            BrowseAction::Invalidate(message) => {
                next.offset = 0;
                next.request.offset = 0;
                next.visible_words.clear();
                next.visible_generation = None;
                next.visible_offset = 0;
                next.total = 0;
                next.status = SearchState::Failed(BrowseFailure::Blocked(message.clone()));
                next.blocked = Some(message);
                next.generation = next.generation.wrapping_add(1);
            }
            BrowseAction::Retry => {
                if self.blocked.is_some() || !matches!(&self.status, SearchState::Failed(_)) {
                    return self;
                }
                next.status = SearchState::Loading;
                next.generation = next.generation.wrapping_add(1);
            }
            BrowseAction::Completed(generation, result) => {
                if generation != self.generation || self.blocked.is_some() {
                    return self;
                }
                next.status = match result {
                    Ok(BrowsePage { words, total }) => {
                        next.visible_offset = next.offset;
                        next.visible_generation = Some(generation);
                        next.visible_words = words;
                        next.total = total;
                        SearchState::Ready
                    }
                    Err(error) => SearchState::Failed(error),
                };
            }
        }
        next.into()
    }
}
