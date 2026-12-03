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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_fetch_is_lazy_and_survives_clearing_query() {
        let state = Rc::new(ExplorerState::default());
        let state = state.reduce(ExplorerAction::QueryChanged(" ".into()));
        assert_eq!(state.search_request, None);
        let state = state.reduce(ExplorerAction::QueryChanged("DuckDB".into()));
        assert_eq!(state.search_request, Some(0));
        let state = state.reduce(ExplorerAction::QueryChanged(String::new()));
        assert_eq!(state.search_request, Some(0));
        let state = state.reduce(ExplorerAction::RetrySearch);
        assert_eq!(state.search_request, Some(1));
    }

    #[test]
    fn navigation_restores_selected_route_after_manual_collapse() {
        let path = "dictionary-data/schema/db.md";
        let state = Rc::new(ExplorerState::new(Some(path)));
        let key = (category(path), topic(path));
        assert!(state.expanded_topics.contains(&key));
        let state = state.reduce(ExplorerAction::ToggleTopic(key.clone()));
        assert!(!state.expanded_topics.contains(&key));
        let state = state.reduce(ExplorerAction::ToggleCategory(category(path)));
        assert!(state.expanded_category.is_none());
        let state = state.reduce(ExplorerAction::RouteChanged(Some(path.into())));
        assert_eq!(state.expanded_category, Some(category(path)));
        assert!(state.expanded_topics.contains(&key));
    }

    #[test]
    fn catalogue_retry_does_not_restart_search() {
        let state = Rc::new(ExplorerState::default())
            .reduce(ExplorerAction::QueryChanged("test".into()))
            .reduce(ExplorerAction::RetryCatalogue);
        assert_eq!(state.catalogue_request, 1);
        assert_eq!(state.search_request, Some(0));
        assert_eq!(state.query, "test");
    }

    #[test]
    fn browsing_clears_search_and_opens_mobile_navigation() {
        let state = Rc::new(ExplorerState::default())
            .reduce(ExplorerAction::QueryChanged("test".into()))
            .reduce(ExplorerAction::BrowseCategory("Engineering".into()));
        assert!(state.query.is_empty());
        assert!(state.mobile_open);
        assert_eq!(state.expanded_category.as_deref(), Some("Engineering"));
        assert_eq!(state.search_request, Some(0));
    }
}
