use std::rc::Rc;
use yew::prelude::*;
use zipeek_core::Word;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchResult {
    Idle,
    Pending,
    Ready(Vec<Word>),
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VocabularySearch {
    pub query: String,
    pub result: SearchResult,
    pub revision: u64,
}

impl Default for VocabularySearch {
    fn default() -> Self {
        Self {
            query: String::new(),
            result: SearchResult::Idle,
            revision: 0,
        }
    }
}

pub enum SearchAction {
    Input(String),
    Retry,
    Resolve(u64, Result<Vec<Word>, String>),
}

impl Reducible for VocabularySearch {
    type Action = SearchAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            SearchAction::Input(query) => {
                if next.query == query {
                    return self;
                }
                next.query = query;
                next.revision = next.revision.wrapping_add(1);
                next.result = if next.query.trim().is_empty() {
                    SearchResult::Idle
                } else {
                    SearchResult::Pending
                };
            }
            SearchAction::Retry => {
                if next.query.trim().is_empty() {
                    return self;
                }
                next.revision = next.revision.wrapping_add(1);
                next.result = SearchResult::Pending;
            }
            SearchAction::Resolve(revision, result) if next.revision == revision => {
                next.result = match result {
                    Ok(items) => SearchResult::Ready(items),
                    Err(error) => SearchResult::Failed(error),
                };
            }
            SearchAction::Resolve(..) => return self,
        }
        Rc::new(next)
    }
}
