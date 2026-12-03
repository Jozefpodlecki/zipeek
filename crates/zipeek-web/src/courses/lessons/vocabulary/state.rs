use super::word_explorer::PAGE_SIZE;

use std::rc::Rc;
use yew::Reducible;
use zipeek_core::Word;

#[derive(Clone, PartialEq)]
pub enum RegionLoad {
    WaitingForDictionary,
    Loading,
    Ready(Rc<Vec<Word>>),
    Failed(String),
    DictionaryUnavailable(String),
}

#[derive(Clone, PartialEq)]
pub struct VocabularyState {
    pub selected: usize,
    pub request: u32,
    pub page: usize,
    pub load: RegionLoad,
}

pub enum VocabularyAction {
    Select(usize),
    Retry,
    DictionaryWaiting {
        selected: usize,
        request: u32,
    },
    DictionaryFailed {
        selected: usize,
        request: u32,
        message: String,
    },
    Loaded {
        selected: usize,
        request: u32,
        result: Result<Rc<Vec<Word>>, String>,
    },
    PreviousPage,
    NextPage,
}

impl Default for VocabularyState {
    fn default() -> Self {
        Self {
            selected: 0,
            request: 0,
            page: 0,
            load: RegionLoad::WaitingForDictionary,
        }
    }
}

impl VocabularyState {
    pub fn page_count(&self, page_size: usize) -> usize {
        match &self.load {
            RegionLoad::Ready(words) => words.len().div_ceil(page_size).max(1),
            _ => 1,
        }
    }
}

impl Reducible for VocabularyState {
    type Action = VocabularyAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            VocabularyAction::Select(index) => {
                if index >= 100 || index == next.selected {
                    return self;
                }
                next.selected = index;
                next.request = next.request.wrapping_add(1);
                next.page = 0;
                next.load = RegionLoad::Loading;
            }
            VocabularyAction::Retry => {
                next.request = next.request.wrapping_add(1);
                next.page = 0;
                next.load = RegionLoad::Loading;
            }
            VocabularyAction::DictionaryWaiting { selected, request } => {
                if selected != next.selected || request != next.request {
                    return self;
                }
                next.page = 0;
                next.load = RegionLoad::WaitingForDictionary;
            }
            VocabularyAction::DictionaryFailed {
                selected,
                request,
                message,
            } => {
                if selected != next.selected || request != next.request {
                    return self;
                }
                next.page = 0;
                next.load = RegionLoad::DictionaryUnavailable(message);
            }
            VocabularyAction::Loaded {
                selected,
                request,
                result,
            } => {
                if selected != next.selected || request != next.request {
                    return self;
                }
                next.page = 0;
                next.load = match result {
                    Ok(words) => RegionLoad::Ready(words),
                    Err(error) => RegionLoad::Failed(error),
                };
            }
            VocabularyAction::PreviousPage => {
                next.page = next.page.saturating_sub(1);
            }
            VocabularyAction::NextPage => {
                if next.page + 1 < next.page_count(PAGE_SIZE) {
                    next.page += 1;
                }
            }
        }
        next.into()
    }
}


