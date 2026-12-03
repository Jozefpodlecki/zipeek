use std::collections::BTreeSet;
use std::rc::Rc;

use yew::prelude::Reducible;

use super::model::{category, topic};

pub type TopicKey = (String, String);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExplorerState {
    pub query: String,
    pub search_request: Option<u32>,
    pub catalogue_request: u32,
    pub mobile_open: bool,
    pub expanded_category: Option<String>,
    pub expanded_topics: BTreeSet<TopicKey>,
}

pub enum ExplorerAction {
    QueryChanged(String),
    RetrySearch,
    RetryCatalogue,
    ToggleMobile,
    BrowseCategory(String),
    ToggleCategory(String),
    ToggleTopic(TopicKey),
    RouteChanged(Option<String>),
}

impl ExplorerState {
    pub fn new(current: Option<&str>) -> Self {
        let mut state = Self::default();
        state.select_route(current);
        state
    }

    fn select_route(&mut self, current: Option<&str>) {
        self.expanded_category = current.map(category);
        self.expanded_topics.clear();
        if let Some(path) = current {
            self.expanded_topics.insert((category(path), topic(path)));
        }
    }
}

impl Reducible for ExplorerState {
    type Action = ExplorerAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut state = (*self).clone();
        match action {
            ExplorerAction::QueryChanged(query) => {
                if !query.trim().is_empty() && state.search_request.is_none() {
                    state.search_request = Some(0);
                }
                state.query = query;
            }
            ExplorerAction::RetrySearch => {
                if let Some(request) = state.search_request {
                    state.search_request = Some(request.wrapping_add(1));
                }
            }
            ExplorerAction::RetryCatalogue => {
                state.catalogue_request = state.catalogue_request.wrapping_add(1);
            }
            ExplorerAction::ToggleMobile => state.mobile_open = !state.mobile_open,
            ExplorerAction::BrowseCategory(category) => {
                state.query.clear();
                state.expanded_category = Some(category);
                state.mobile_open = true;
            }
            ExplorerAction::ToggleCategory(category) => {
                state.expanded_category = if state.expanded_category.as_ref() == Some(&category) {
                    None
                } else {
                    Some(category)
                };
            }
            ExplorerAction::ToggleTopic(key) => {
                if !state.expanded_topics.remove(&key) {
                    state.expanded_topics.insert(key);
                }
            }
            ExplorerAction::RouteChanged(path) => {
                state.select_route(path.as_deref());
                state.mobile_open = false;
            }
        }
        Rc::new(state)
    }
}

