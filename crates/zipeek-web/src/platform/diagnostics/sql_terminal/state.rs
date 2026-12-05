use std::rc::Rc;

use serde_json::{Map, Value};
use yew::prelude::*;

const MAX_QUERY_TABS: usize = 8;
const INITIAL_QUERY: &str = "SELECT id, simplified, pinyin FROM lexical_entries LIMIT 10";

#[derive(Clone, PartialEq)]
pub enum QueryResult {
    Running,
    Failed(String),
    Ready(Vec<Map<String, Value>>),
}

#[derive(Clone, PartialEq)]
pub struct QueryTab {
    pub(super) id: u64,
    pub(super) statement: String,
    pub(super) result: Option<QueryResult>,
    pub(super) submitted: Option<String>,
    pub(super) generation: u64,
}

#[derive(Clone, PartialEq)]
pub struct WorkspaceState {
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
                submitted: None,
                generation: 0,
            }],
        }
    }
}

pub enum WorkspaceAction {
    New(u64),
    Select(u64),
    Close(u64),
    Edit(u64, String),
    Begin(u64, String),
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
                    submitted: None,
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
                    tab.submitted = None;
                }
            }
            WorkspaceAction::Begin(id, statement) => {
                if let Some(tab) = next.tabs.iter_mut().find(|tab| tab.id == id) {
                    tab.generation = tab.generation.saturating_add(1);
                    tab.submitted = Some(statement);
                    tab.result = Some(QueryResult::Running);
                }
            }
            WorkspaceAction::Complete(id, generation, submitted, outcome) => {
                if let Some(tab) = next.tabs.iter_mut().find(|tab| tab.id == id) {
                    if tab.submitted.as_ref() == Some(&submitted)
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
