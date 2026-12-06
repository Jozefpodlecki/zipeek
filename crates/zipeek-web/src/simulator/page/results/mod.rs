mod charts;
mod execution;
mod history;
mod outcomes;
mod performance;

use crate::simulator::task::SimulatorTaskState;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ReportTaskProps {
    pub task: SimulatorTaskState,
}

pub use execution::{ExecutionReport, report_state_icon, report_stop_action};
