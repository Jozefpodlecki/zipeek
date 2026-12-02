use std::rc::Rc;

use serde_json::{Map, Value};
use yew::prelude::*;

const MAX_QUERY_TABS: usize = 8;
const INITIAL_QUERY: &str = "SELECT id, simplified, pinyin FROM lexical_entries LIMIT 10";

#[derive(Clone, PartialEq)]
pub(super) enum QueryResult {
    Running,
    Failed(String),
    Ready(Vec<Map<String, Value>>),
}

#[derive(Clone, PartialEq)]
pub(super) struct QueryTab {
    pub(super) id: u64,
    pub(super) statement: String,
    pub(super) result: Option<QueryResult>,
    pub(super) generation: u64,
}

#[derive(Clone, PartialEq)]
pub(super) struct WorkspaceState {
    pub(super) selected: u64,
    pub(super) tabs: Vec<QueryTab>,
}

impl Default for WorkspaceState {
    fn default() -> Self {
        Self {
            selected: 1,
            tabs: vec![QueryTab {
                id: 1,
                statement: INITIAL_QUERY.to_owned(),
                result: None,
                generation: 0,
            }],
        }
    }
}

pub(super) enum WorkspaceAction {
    New(u64),
    Select(u64),
    Close(u64),
    Edit(u64, String),
    Begin(u64),
    Complete(u64, u64, String, Result<Vec<Map<String, Value>>, String>),
}

impl Reducible for WorkspaceState {
    type Action = WorkspaceAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            WorkspaceAction::New(id) => {
                if next.tabs.len() == MAX_QUERY_TABS {
                    next.tabs.remove(0);
                }
                next.tabs.push(QueryTab {
                    id,
                    statement: String::new(),
                    result: None,
                    generation: 0,
                });
                next.selected = id;
            }
            WorkspaceAction::Select(id) => {
                if next.tabs.iter().any(|tab| tab.id == id) {
                    next.selected = id;
                }
            }
            WorkspaceAction::Close(id) => {
                if next.tabs.len() > 1 {
                    next.tabs.retain(|tab| tab.id != id);
                    if next.selected == id {
                        next.selected = next.tabs.last().map(|tab| tab.id).unwrap_or(next.selected);
                    }
                }
            }
            WorkspaceAction::Edit(id, statement) => {
                if let Some(tab) = next.tabs.iter_mut().find(|tab| tab.id == id) {
                    tab.statement = statement;
                    tab.result = None;
                }
            }
            WorkspaceAction::Begin(id) => {
                if let Some(tab) = next.tabs.iter_mut().find(|tab| tab.id == id) {
                    tab.generation = tab.generation.saturating_add(1);
                    tab.result = Some(QueryResult::Running);
                }
            }
            WorkspaceAction::Complete(id, generation, submitted, outcome) => {
                if let Some(tab) = next.tabs.iter_mut().find(|tab| tab.id == id) {
                    if tab.statement == submitted
                        && tab.generation == generation
                        && matches!(&tab.result, Some(QueryResult::Running))
                    {
                        tab.result = Some(match outcome {
                            Ok(rows) => QueryResult::Ready(rows),
                            Err(message) => QueryResult::Failed(message),
                        });
                    }
                }
            }
        }
        Rc::new(next)
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_tabs_keep_editors_and_results_isolated() {
        let mut state = Rc::new(WorkspaceState::default());
        state = state.reduce(WorkspaceAction::New(2));
        state = state.reduce(WorkspaceAction::Edit(2, "SELECT 1".into()));
        state = state.reduce(WorkspaceAction::Begin(2));
        state = state.reduce(WorkspaceAction::Complete(2, 1, "SELECT 1".into(), Ok(vec![])));
        assert!(matches!(state.tabs[1].result, Some(QueryResult::Ready(_))));
        assert!(state.tabs[0].result.is_none());
        state = state.reduce(WorkspaceAction::Edit(2, "SELECT 2".into()));
        assert!(state.tabs[1].result.is_none());
        state = state.reduce(WorkspaceAction::Complete(2, 1, "SELECT 1".into(), Ok(vec![])));
        assert!(state.tabs[1].result.is_none());
    }

    #[test]
    fn query_tabs_bound_count_and_preserve_one_editor() {
        let mut state = Rc::new(WorkspaceState::default());
        for id in 2..=10 {
            state = state.reduce(WorkspaceAction::New(id));
        }
        assert_eq!(state.tabs.len(), MAX_QUERY_TABS);
        assert_eq!(state.tabs.first().map(|tab| tab.id), Some(3));
        state = state.reduce(WorkspaceAction::Select(4));
        state = state.reduce(WorkspaceAction::Close(4));
        assert_eq!(state.selected, 10);
        for id in 3..=9 {
            state = state.reduce(WorkspaceAction::Close(id));
        }
        assert_eq!(state.tabs.len(), 1);
        state = state.reduce(WorkspaceAction::Close(10));
        assert_eq!(state.tabs.len(), 1);
    }

    #[test]
    fn old_completion_cannot_replace_newer_identical_query() {
        let mut state = Rc::new(WorkspaceState::default());
        state = state.reduce(WorkspaceAction::Begin(1));
        state = state.reduce(WorkspaceAction::Begin(1));
        state = state.reduce(WorkspaceAction::Complete(
            1,
            1,
            INITIAL_QUERY.into(),
            Err("old request".into()),
        ));
        assert!(matches!(state.tabs[0].result, Some(QueryResult::Running)));
        state = state.reduce(WorkspaceAction::Complete(
            1,
            2,
            INITIAL_QUERY.into(),
            Ok(vec![]),
        ));
        assert!(matches!(state.tabs[0].result, Some(QueryResult::Ready(_))));
    }

}
