use super::RecordingAudit;
use super::report::ScenarioReport;
use chrono::{DateTime, Utc};
use std::rc::Rc;
use yew::Reducible;
use zipeek_simulator::{Scenario, ScenarioConfiguration};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskPhase {
    Idle,
    Running,
    Stopping,
    Complete,
    Failed,
    Stopped,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StoragePhase {
    #[default]
    Untouched,
    Replacing,
    Recording,
    Verified,
}

#[derive(Clone, PartialEq)]
pub struct RunMilestone {
    pub progress: usize,
    pub stage: &'static str,
    pub detail: String,
}

#[derive(Clone, PartialEq)]
pub struct SimulatorTaskState {
    pub phase: TaskPhase,
    pub progress: usize,
    pub scenario: Option<Rc<Scenario>>,
    pub report: Option<Rc<ScenarioReport>>,
    pub configuration: Option<ScenarioConfiguration>,
    pub end_at: Option<DateTime<Utc>>,
    pub error: Option<String>,
    pub recording_audit: Option<RecordingAudit>,
    pub storage_phase: StoragePhase,
    pub stage: &'static str,
    pub milestones: Vec<RunMilestone>,
}

impl Default for SimulatorTaskState {
    fn default() -> Self {
        Self {
            phase: TaskPhase::Idle,
            progress: 0,
            scenario: None,
            report: None,
            configuration: None,
            end_at: None,
            error: None,
            recording_audit: None,
            storage_phase: StoragePhase::Untouched,
            stage: "Ready",
            milestones: Vec::new(),
        }
    }
}

impl SimulatorTaskState {
    pub const fn running(&self) -> bool {
        matches!(self.phase, TaskPhase::Running | TaskPhase::Stopping)
    }
    pub const fn storage_message(&self) -> &'static str {
        match self.storage_phase {
            StoragePhase::Untouched => "This run has not started replacing learning history.",
            StoragePhase::Replacing => {
                "History replacement started. The database may be empty or partially replaced."
            }
            StoragePhase::Recording => {
                "Previous history was cleared. Partial replacement records remain if this run stops or fails."
            }
            StoragePhase::Verified => {
                "Replacement records and recognition projections were verified."
            }
        }
    }
}

pub enum TaskAction {
    Begin(ScenarioConfiguration, DateTime<Utc>),
    Progress {
        progress: usize,
        stage: &'static str,
        detail: String,
    },
    Generated {
        scenario: Rc<Scenario>,
        report: Rc<ScenarioReport>,
    },
    Storage(StoragePhase),
    Recorded(RecordingAudit),
    Stop,
    Finish {
        error: Option<String>,
        cancelled: bool,
    },
}

impl Reducible for SimulatorTaskState {
    type Action = TaskAction;
    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            TaskAction::Begin(configuration, end_at) => {
                if self.running() {
                    return self;
                }
                next = Self {
                    phase: TaskPhase::Running,
                    stage: "Generating",
                    configuration: Some(configuration),
                    end_at: Some(end_at),
                    ..Self::default()
                };
            }
            TaskAction::Progress {
                progress,
                stage,
                detail,
            } => {
                if !self.running() {
                    return self;
                }
                next.progress = progress.clamp(self.progress, 100);
                if next.milestones.last().is_none_or(|last| {
                    last.stage != stage || last.progress / 10 != next.progress / 10
                }) {
                    next.milestones.push(RunMilestone {
                        progress: next.progress,
                        stage,
                        detail,
                    });
                    if next.milestones.len() > 24 {
                        next.milestones.remove(0);
                    }
                }
                next.stage = stage;
            }
            TaskAction::Generated { scenario, report } => {
                if !self.running() {
                    return self;
                }
                next.scenario = Some(scenario);
                next.report = Some(report);
            }
            TaskAction::Storage(phase) => {
                if !self.running() {
                    return self;
                }
                next.storage_phase = phase;
            }
            TaskAction::Recorded(audit) => {
                if !self.running() {
                    return self;
                }
                next.recording_audit = Some(audit);
            }
            TaskAction::Stop => {
                if self.phase != TaskPhase::Running {
                    return self;
                }
                next.phase = TaskPhase::Stopping;
            }
            TaskAction::Finish { error, cancelled } => {
                if !self.running() {
                    return self;
                }
                if cancelled || self.phase == TaskPhase::Stopping {
                    next.phase = TaskPhase::Stopped;
                    next.stage = "Stopped";
                } else if error.is_some() {
                    next.phase = TaskPhase::Failed;
                    next.stage = "Failed";
                } else {
                    next.phase = TaskPhase::Complete;
                    next.stage = "Complete";
                    next.progress = 100;
                    next.storage_phase = StoragePhase::Verified;
                }
                next.error = if cancelled { None } else { error };
            }
        }
        Rc::new(next)
    }
}
