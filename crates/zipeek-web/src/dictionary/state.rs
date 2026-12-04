use js_sys::decode_uri_component;

use std::rc::Rc;
use yew::Reducible;
use zipeek_core::{HskLevel, HskSystem, Word};

use crate::dictionary::BrowseField;
use crate::dictionary::BrowsePage;
use crate::dictionary::BrowseSearch;

pub const PAGE_SIZE: u32 = 10;

#[derive(Clone, PartialEq)]
pub enum SearchState {
    Loading,
    Ready,
    Failed(String),
}

#[derive(Clone, PartialEq)]
pub struct BrowseState {
    pub request: BrowseSearch,
    pub offset: u32,
    pub visible_offset: u32,
    pub visible_generation: Option<u64>,
    pub scroll_top: i32,
    pub visible_words: Vec<Word>,
    pub total: u32,
    pub status: SearchState,
    pub blocked: Option<String>,
    pub generation: u64,
    pub query_text: String,
    pub field: String,
    pub hsk: String,
    pub pos: String,
    pub category: String,
    pub word_set: String,
}

pub enum BrowseInput {
    QueryText(String),
    Field(String),
    Hsk(String),
    PartOfSpeech(String),
    Category(String),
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
    Scroll(i32),
    First,
    Last,
    Previous,
    Next,
    SetChanged(Vec<i32>),
    Invalidate(String),
    Completed(u64, Result<BrowsePage, String>),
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
            field: selected_field(&self.field),
            hsk: selected_hsk(&self.hsk),
            part_of_speech: if self.pos.is_empty() {
                vec![]
            } else {
                vec![self.pos.clone()]
            },
            categories: if self.category.is_empty() {
                vec![]
            } else {
                vec![self.category.clone()]
            },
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

pub fn selected_hsk(value: &str) -> Option<HskLevel> {
    let (system, number) = value.split_once(':')?;
    let system = HskSystem::from_code(system)?;
    let number = number.parse::<i32>().ok()?;
    HskLevel::try_from((system, number)).ok()
}

fn selected_field(value: &str) -> BrowseField {
    match value {
        "hanzi" => BrowseField::Hanzi,
        "pinyin" => BrowseField::Pinyin,
        "english" => BrowseField::English,
        "english_fts" => BrowseField::EnglishFts,
        _ => BrowseField::All,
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
            scroll_top: 0,
            visible_words: Vec::new(),
            total: 0,
            status: SearchState::Loading,
            blocked: None,
            generation: 0,
            query_text: String::new(),
            field: "all".to_owned(),
            hsk: String::new(),
            pos: String::new(),
            category: String::new(),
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
                BrowseInput::Field(value) => next.field = value,
                BrowseInput::Hsk(value) => next.hsk = value,
                BrowseInput::PartOfSpeech(value) => next.pos = value,
                BrowseInput::Category(value) => next.category = value,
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
                next.field = "hanzi".to_owned();
                next.hsk.clear();
                next.pos.clear();
                next.category.clear();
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
                next.field = "all".to_owned();
                next.hsk.clear();
                next.pos.clear();
                next.category.clear();
                next.word_set.clear();
            }
            BrowseAction::Scroll(value) => {
                let value = value.max(0);
                if value == self.scroll_top {
                    return self;
                }
                next.scroll_top = value;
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
                next.scroll_top = 0;
                next.status = SearchState::Failed(message.clone());
                next.blocked = Some(message);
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
                        next.scroll_top = 0;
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
