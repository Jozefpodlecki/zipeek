mod charts;
mod dashboard;
mod learning_history;
mod learning_time;

pub(crate) use dashboard::StatsPage;
pub(crate) use learning_history::{commit as commit_learning_event, erase as erase_learning_history, query as query_learning_history, wipe_progress as wipe_learning_progress};
pub(crate) use learning_time::capture as capture_learning_time;
