use super::{
    RecordingSummary,
    error::{SimulatorFailure, SimulatorTaskError},
    report::ScenarioReport,
};
use chrono::{DateTime, Utc};
use std::rc::Rc;
use yew::Reducible;
use zipeek_db::learning::simulation::{
    SimulationHostOperation, SimulationWorkerEvent, SimulationWorkerMetrics,
};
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
            Self::Complete => 5,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Ready => "Ready",
            Self::Preflight => "Catalogue preflight",
            Self::Generating => "Generating",
            Self::Replacing => "Replacing history",
            Self::Recording => "Recording",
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
    Committed,
    Interrupted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordingBatchKind {
    StudySets,
    LearningEvents,
}

impl RecordingBatchKind {
    const fn label(self) -> &'static str {
        match self {
            Self::StudySets => "Importing study sets",
            Self::LearningEvents => "Importing learning events",
        }
    }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResponsivenessOperation {
    Heartbeat,
    ScenarioSetup,
    GenerationStep,
    ScenarioFinalization,
    ReportPreparation,
    StudySetEncoding,
    EventPreparation,
    Database(SimulationHostOperation),
}

impl ResponsivenessOperation {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Heartbeat => "Unattributed heartbeat delay",
            Self::ScenarioSetup => "Scenario setup",
            Self::GenerationStep => "Scenario generation step",
            Self::ScenarioFinalization => "Scenario finalization",
            Self::ReportPreparation => "Report preparation",
            Self::StudySetEncoding => "Study set encoding",
            Self::EventPreparation => "Event preparation / evidence serialization",
            Self::Database(operation) => operation.label(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResponsivenessSample {
    pub operation: ResponsivenessOperation,
    pub stage: SimulatorStage,
    pub progress: usize,
    pub elapsed_ms: u64,
    pub run_elapsed_ms: u64,
    pub batch: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResponsivenessMetrics {
    pub heartbeat_delays: usize,
    pub longest_delay_ms: u64,
    pub slow_operations: usize,
    pub longest_operation_ms: u64,
    pub measured_excess_ms: u64,
    pub recent: Vec<ResponsivenessSample>,
    pub progress_updates: usize,
}

impl ResponsivenessMetrics {
    fn observe(&mut self, sample: ResponsivenessSample) {
        if sample.elapsed_ms < 50 {
            return;
        }
        if sample.operation == ResponsivenessOperation::Heartbeat {
            self.heartbeat_delays += 1;
            self.longest_delay_ms = self.longest_delay_ms.max(sample.elapsed_ms);
        } else {
            self.slow_operations += 1;
            self.longest_operation_ms = self.longest_operation_ms.max(sample.elapsed_ms);
            self.measured_excess_ms = self
                .measured_excess_ms
                .saturating_add(sample.elapsed_ms.saturating_sub(50));
        }
        if self.recent.len() == 32 {
            self.recent.remove(0);
        }
        self.recent.push(sample);
    }
}

#[derive(Clone, PartialEq)]
pub struct SimulatorTaskState {
    pub phase: TaskPhase,
    pub mode: RunMode,
    run_id: u64,
    pub progress: usize,
    pub detail: String,
    pub scenario: Option<Rc<Scenario>>,
    pub report: Option<Rc<ScenarioReport>>,
    pub configuration: Option<ScenarioConfiguration>,
    pub end_at: Option<DateTime<Utc>>,
    pub error: Option<SimulatorFailure>,
    pub recording_summary: Option<RecordingSummary>,
    pub storage_phase: StoragePhase,
    pub stage: SimulatorStage,
    pub milestones: Vec<RunMilestone>,
    pub timings: Vec<StageTiming>,
    pub elapsed_ms: u64,
    pub batch_statements: Option<(usize, usize)>,
    pub worker_metrics: Option<SimulationWorkerMetrics>,
    pub responsiveness: ResponsivenessMetrics,
    batch_number: usize,
    last_sample_ms: u64,
}

impl Default for SimulatorTaskState {
    fn default() -> Self {
        Self {
            phase: TaskPhase::Idle,
            mode: RunMode::default(),
            run_id: 0,
            progress: 0,
            detail: String::new(),
            scenario: None,
            report: None,
            configuration: None,
            end_at: None,
            error: None,
            recording_summary: None,
            storage_phase: StoragePhase::Untouched,
            stage: SimulatorStage::Ready,
            milestones: Vec::new(),
            timings: Vec::new(),
            elapsed_ms: 0,
            batch_statements: None,
            worker_metrics: None,
            responsiveness: ResponsivenessMetrics::default(),
            batch_number: 0,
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
    pub const fn run_id(&self) -> u64 {
        self.run_id
    }

    pub fn batch_work_label(&self, completed: usize, total: usize) -> String {
        if self.batch_number == 0 || total == 0 {
            return "No current import work units".into();
        }
        format!(
            "Batch {} · {completed}/{total} work units",
            self.batch_number
        )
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
            "{}\nStage: {}\nProgress: {}%\nError: {}\nEnd: {}\nConfiguration: {:#?}\nStorage: {}\nRecording summary: {:#?}\nBrowser worker metrics: {:#?}\nResponsiveness: {:#?}\nCheckpoints:\n{}",
            error.code(),
            self.stage.label(),
            self.progress,
            error,
            end_at,
            self.configuration,
            self.storage_message(),
            self.recording_summary,
            self.worker_metrics,
            self.responsiveness,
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
            StoragePhase::Interrupted => {
                "Replacement interrupted. Partial records may remain. A confirmed rerun can replace them; previous history is not automatically restored."
            }
            StoragePhase::Committed => {
                "All intended parent records were committed."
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
    Recorded(RecordingSummary),
    BatchStatements(usize, usize),
    WorkerEvent(SimulationWorkerEvent),
    HostWork(ResponsivenessOperation, u64, u64),
    BatchStarted(RecordingBatchKind),
    Stop,
    Finish {
        result: Result<Option<RecordingSummary>, SimulatorFailure>,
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
                next.responsiveness.progress_updates += 1;
                next.progress = progress.clamp(self.progress, 99);
                next.detail = detail.clone();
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
                if stage != self.stage && stage != SimulatorStage::Recording {
                    next.batch_statements = None;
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
                    )
                {
                    return self;
                }
                next.storage_phase = phase;
            }
            TaskAction::Recorded(summary) => {
                if !self.running() {
                    return self;
                }
                if self.mode != RunMode::Replace
                    || self.storage_phase != StoragePhase::Recording
                {
                    return self;
                }
                next.recording_summary = Some(summary);
                next.batch_statements = None;
                next.detail = "Preparing next batch".to_owned();
            }
            TaskAction::BatchStarted(kind) => {
                next.batch_number += 1;
                next.batch_statements = None;
                next.detail = kind.label().to_owned();
            }
            TaskAction::BatchStatements(completed, total) => {
                if self.stage != SimulatorStage::Recording || completed > total || total == 0 {
                    return self;
                }
                next.batch_statements = Some((completed, total));
                next.responsiveness.progress_updates += 1;
            }
            TaskAction::HostWork(operation, elapsed_ms, now_ms) => {
                next.responsiveness.observe(ResponsivenessSample {
                    operation,
                    stage: self.stage,
                    progress: self.progress,
                    elapsed_ms,
                    run_elapsed_ms: self.elapsed_ms.saturating_add(self.live_delta_ms(now_ms)),
                    batch: self.batch_number,
                });
            }
            TaskAction::WorkerEvent(event) => {
                if self.stage != SimulatorStage::Recording {
                    return self;
                }
                next.worker_metrics
                    .get_or_insert_with(SimulationWorkerMetrics::default)
                    .observe(event);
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
                        Ok(Some(summary))
                            if self.mode == RunMode::Replace
                                && self.storage_phase == StoragePhase::Recording
                                && self.scenario.is_some()
                                && self.report.is_some()
                                && self.recording_summary == Some(summary) =>
                        {
                            next.recording_summary = Some(summary);
                            next.storage_phase = StoragePhase::Committed;
                            next.phase = TaskPhase::Complete;
                        }
                        Ok(summary) => {
                            if summary.is_some() {
                                next.recording_summary = summary;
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
                    next.detail = if self.mode == RunMode::Preview {
                        "Preview ready; history unchanged".to_owned()
                    } else {
                        "All recording batches committed".to_owned()
                    };
                    next.milestones.push(RunMilestone {
                        progress: 100,
                        stage: SimulatorStage::Complete,
                        detail: next.detail.clone(),
                    });
                    if next.milestones.len() > 24 {
                        next.milestones.remove(0);
                    }
                } else if self.storage_phase != StoragePhase::Untouched {
                    next.storage_phase = StoragePhase::Interrupted;
                }
            }
        }
        Rc::new(next)
    }
}
