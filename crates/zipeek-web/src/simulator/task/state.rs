use super::{
    RecordingAudit,
    error::{SimulatorFailure, SimulatorTaskError},
    report::ScenarioReport,
};
use chrono::{DateTime, Utc};
use std::rc::Rc;
use yew::Reducible;
use zipeek_simulator::{Scenario, ScenarioConfiguration};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RunMode {
    Preview,
    #[default]
    Replace,
}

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
pub enum SimulatorStage {
    #[default]
    Ready,
    Preflight,
    Generating,
    Replacing,
    Recording,
    Verifying,
    Complete,
}

impl SimulatorStage {
    const fn rank(self) -> u8 {
        match self {
            Self::Ready => 0,
            Self::Preflight => 1,
            Self::Generating => 2,
            Self::Replacing => 3,
            Self::Recording => 4,
            Self::Verifying => 5,
            Self::Complete => 6,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Ready => "Ready",
            Self::Preflight => "Catalogue preflight",
            Self::Generating => "Generating",
            Self::Replacing => "Replacing history",
            Self::Recording => "Recording",
            Self::Verifying => "Verifying",
            Self::Complete => "Complete",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StoragePhase {
    #[default]
    Untouched,
    Replacing,
    Recording,
    Verifying,
    Verified,
    Interrupted,
}

#[derive(Clone, PartialEq)]
pub struct RunMilestone {
    pub progress: usize,
    pub stage: SimulatorStage,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageTiming {
    pub stage: SimulatorStage,
    pub elapsed_ms: u64,
}

#[derive(Clone, PartialEq)]
pub struct SimulatorTaskState {
    pub phase: TaskPhase,
    pub mode: RunMode,
    run_id: u64,
    pub progress: usize,
    pub scenario: Option<Rc<Scenario>>,
    pub report: Option<Rc<ScenarioReport>>,
    pub configuration: Option<ScenarioConfiguration>,
    pub end_at: Option<DateTime<Utc>>,
    pub error: Option<SimulatorFailure>,
    pub recording_audit: Option<RecordingAudit>,
    pub storage_phase: StoragePhase,
    pub stage: SimulatorStage,
    pub milestones: Vec<RunMilestone>,
    pub timings: Vec<StageTiming>,
    pub elapsed_ms: u64,
    pub batch_statements: Option<(usize, usize)>,
    last_sample_ms: u64,
}

impl Default for SimulatorTaskState {
    fn default() -> Self {
        Self {
            phase: TaskPhase::Idle,
            mode: RunMode::default(),
            run_id: 0,
            progress: 0,
            scenario: None,
            report: None,
            configuration: None,
            end_at: None,
            error: None,
            recording_audit: None,
            storage_phase: StoragePhase::Untouched,
            stage: SimulatorStage::Ready,
            milestones: Vec::new(),
            timings: Vec::new(),
            elapsed_ms: 0,
            batch_statements: None,
            last_sample_ms: 0,
        }
    }
}

impl SimulatorTaskState {
    fn sample(&mut self, now_ms: u64) {
        let delta = now_ms.saturating_sub(self.last_sample_ms);
        self.last_sample_ms = now_ms;
        self.elapsed_ms = self.elapsed_ms.saturating_add(delta);
        if let Some(timing) = self
            .timings
            .last_mut()
            .filter(|timing| timing.stage == self.stage)
        {
            timing.elapsed_ms = timing.elapsed_ms.saturating_add(delta);
        } else {
            self.timings.push(StageTiming {
                stage: self.stage,
                elapsed_ms: delta,
            });
        }
    }

    pub fn live_delta_ms(&self, now_ms: u64) -> u64 {
        if self.running() {
            now_ms.saturating_sub(self.last_sample_ms)
        } else {
            0
        }
    }

    pub const fn running(&self) -> bool {
        matches!(self.phase, TaskPhase::Running | TaskPhase::Stopping)
    }
    pub fn failure_report(&self) -> Option<String> {
        let error = self.error.as_ref()?;
        let end_at = self
            .end_at
            .map(|date| date.format("%Y-%m-%d %H:%M UTC").to_string())
            .unwrap_or_else(|| "Unavailable".into());
        let trace = self
            .milestones
            .iter()
            .map(|milestone| {
                format!(
                    "{}% {}: {}",
                    milestone.progress,
                    milestone.stage.label(),
                    milestone.detail
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        Some(format!(
            "{}\nStage: {}\nProgress: {}%\nError: {}\nEnd: {}\nConfiguration: {:#?}\nStorage: {}\nAudit: {:#?}\nCheckpoints:\n{}",
            error.code(),
            self.stage.label(),
            self.progress,
            error,
            end_at,
            self.configuration,
            self.storage_message(),
            self.recording_audit,
            trace,
        ))
    }

    pub const fn storage_message(&self) -> &'static str {
        match self.storage_phase {
            StoragePhase::Untouched => "Learning history unchanged: replacement has not started.",
            StoragePhase::Replacing => {
                "History replacement started. The database may be empty or partially replaced."
            }
            StoragePhase::Recording => {
                "Previous history was cleared. Partial replacement records remain if this run stops or fails."
            }
            StoragePhase::Verifying => "Batches committed; verifying replacement evidence.",
            StoragePhase::Interrupted => {
                "Replacement interrupted. Partial records may remain. A confirmed rerun can replace them; previous history is not automatically restored."
            }
            StoragePhase::Verified => {
                "Replacement records and recognition projections were verified."
            }
        }
    }
}

pub enum TaskAction {
    Begin(ScenarioConfiguration, DateTime<Utc>, u64, RunMode),
    Progress {
        progress: usize,
        stage: SimulatorStage,
        detail: String,
        now_ms: u64,
    },
    Generated {
        scenario: Rc<Scenario>,
        report: Rc<ScenarioReport>,
    },
    Storage(StoragePhase),
    Recorded(RecordingAudit),
    BatchStatements(usize, usize),
    Stop,
    Finish {
        result: Result<Option<RecordingAudit>, SimulatorFailure>,
        cancelled: bool,
        now_ms: u64,
    },
}

impl Reducible for SimulatorTaskState {
    type Action = (u64, TaskAction);
    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let (run_id, action) = action;
        if matches!(&action, TaskAction::Begin(..)) {
            if self.running() || run_id <= self.run_id {
                return self;
            }
        } else if run_id != self.run_id || !self.running() {
            return self;
        }
        // Reject stale stage updates and duplicate payloads before copying the run.
        match &action {
            TaskAction::Progress { stage, .. } if stage.rank() < self.stage.rank() => return self,
            TaskAction::Generated { .. } if self.scenario.is_some() => return self,
            TaskAction::Stop if self.phase != TaskPhase::Running => return self,
            _ => {}
        }
        let mut next = (*self).clone();
        match action {
            TaskAction::Begin(configuration, end_at, now_ms, mode) => {
                if self.running() {
                    return self;
                }
                next = Self {
                    phase: TaskPhase::Running,
                    mode,
                    run_id,
                    stage: SimulatorStage::Preflight,
                    configuration: Some(configuration),
                    end_at: Some(end_at),
                    last_sample_ms: now_ms,
                    ..Self::default()
                };
            }
            TaskAction::Progress {
                progress,
                stage,
                detail,
                now_ms,
            } => {
                if !self.running() {
                    return self;
                }
                next.sample(now_ms);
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
                if self.mode != RunMode::Replace
                    || !matches!(
                        (self.storage_phase, phase),
                        (StoragePhase::Untouched, StoragePhase::Replacing)
                            | (StoragePhase::Replacing, StoragePhase::Recording)
                            | (StoragePhase::Recording, StoragePhase::Verifying)
                    )
                {
                    return self;
                }
                next.storage_phase = phase;
            }
            TaskAction::Recorded(audit) => {
                if !self.running() {
                    return self;
                }
                if self.mode != RunMode::Replace
                    || !matches!(
                        self.storage_phase,
                        StoragePhase::Recording | StoragePhase::Verifying
                    )
                {
                    return self;
                }
                next.recording_audit = Some(audit);
                next.batch_statements = None;
            }
            TaskAction::BatchStatements(completed, total) => {
                if self.stage != SimulatorStage::Recording || completed > total || total == 0 {
                    return self;
                }
                next.batch_statements = Some((completed, total));
            }
            TaskAction::Stop => {
                if self.phase != TaskPhase::Running {
                    return self;
                }
                next.phase = TaskPhase::Stopping;
            }
            TaskAction::Finish {
                result,
                cancelled,
                now_ms,
            } => {
                next.sample(now_ms);
                next.batch_statements = None;
                if cancelled || self.phase == TaskPhase::Stopping {
                    next.phase = TaskPhase::Stopped;
                } else {
                    match result {
                        Ok(None)
                            if self.mode == RunMode::Preview
                                && self.storage_phase == StoragePhase::Untouched
                                && self.scenario.is_some()
                                && self.report.is_some() =>
                        {
                            next.phase = TaskPhase::Complete;
                        }
                        Ok(Some(audit))
                            if self.mode == RunMode::Replace
                                && self.storage_phase == StoragePhase::Verifying
                                && self.scenario.is_some()
                                && self.report.is_some()
                                && !audit.has_discrepancies() =>
                        {
                            next.recording_audit = Some(audit);
                            next.storage_phase = StoragePhase::Verified;
                            next.phase = TaskPhase::Complete;
                        }
                        Ok(audit) => {
                            if audit.is_some() {
                                next.recording_audit = audit;
                            }
                            next.phase = TaskPhase::Failed;
                            next.error =
                                Some(SimulatorFailure::new(SimulatorTaskError::InvalidCompletion));
                        }
                        Err(error) => {
                            next.phase = TaskPhase::Failed;
                            next.error = Some(error);
                        }
                    }
                }
                if next.phase == TaskPhase::Complete {
                    next.stage = SimulatorStage::Complete;
                    next.progress = 100;
                } else if self.storage_phase != StoragePhase::Untouched {
                    next.storage_phase = StoragePhase::Interrupted;
                }
            }
        }
        Rc::new(next)
    }
}
