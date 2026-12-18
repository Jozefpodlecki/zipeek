mod capability;
mod difficulty;
pub use difficulty::*;
pub use capability::{RefinementCapability, RefinementTarget};
pub use zipeek_data_protocol::visual::{VisualAssessmentDraft, VisualAssessmentOutcome};
pub use zipeek_data_protocol::{ReviewStatus, visual::VISUAL_INPUT_CONTRACT};

use serde::{Deserialize, Serialize};
use zipeek_data_protocol::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawKey {
    pub snapshot_id: u32,
    pub record_id: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SenseRevision {
    pub id: Option<u32>,
    pub glosses: Vec<String>,
    pub definition: Option<String>,
    pub definition_zh: Option<String>,
    pub usage_note: Option<String>,
    pub parts_of_speech: Vec<GrammaticalClass>,
    pub category_ids: Vec<u32>,
    pub qualifiers: Vec<UsageQualifier>,
    pub regions: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LexicalChangeSet {
    pub entry_id: u32,
    pub expected_revision: u64,
    pub kind: Option<EntryKind>,
    pub expression_subtype: Option<ExpressionSubtype>,
    pub senses: Vec<SenseRevision>,
    pub evidence: Vec<RawKey>,
    pub rationale: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Attribution {
    pub provider: String,
    pub model: String,
    pub reasoning: Option<String>,
    pub contract: String,
    #[serde(default)]
    pub supplementary: Vec<ExternalEvidence>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Claim {
    pub capability: RefinementCapability,
    pub target: String,
    pub target_identity: RefinementTarget,
    pub attempt: u32,
    pub revision: u64,
}

impl Claim {
    pub fn lexical_entry_id(&self) -> Option<u32> {
        match (self.capability, self.target_identity) {
            (RefinementCapability::Lexical, RefinementTarget::Entry { entry_id })
                if self.target_identity.key(self.capability).as_deref() == Some(self.target.as_str()) =>
            {
                Some(entry_id.get())
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum RefinementRequest {
    Initialize,
    Prepare,
    PrepareDifficulty,
    PrepareVisual,
    VisualResearch { claim: Claim },
    CommitVisual {
        claim: Claim,
        input_sha256: String,
        draft: VisualAssessmentDraft,
        attribution: Attribution,
        latency_ms: u64,
    },
    DifficultyResearch { claim: Claim },
    CommitDifficulty {
        claim: Claim,
        input_sha256: String,
        drafts: DifficultyMetricDrafts,
        attribution: Attribution,
        latency_ms: u64,
    },
    Status,
    Claim {
        capability: RefinementCapability,
        max_attempts: u32,
    },
    ClaimEntry {
        capability: RefinementCapability,
        max_attempts: u32,
        entry_id: u32,
    },
    Entry {
        entry_id: u32,
    },
    Raw {
        key: RawKey,
    },
    Search {
        query: String,
    },
    Categories {
        query: String,
    },
    Grammar {
        query: String,
    },
    History {
        request: HistoryRequest,
    },
    Commit {
        claim: Claim,
        changes: LexicalChangeSet,
        attribution: Attribution,
        latency_ms: u64,
    },
    Finish {
        claim: Claim,
        state: JobOutcome,
        decision: Option<RefinementDecision>,
        error: Option<String>,
        retry_after_ms: u64,
        latency_ms: u64,
    },
    Event {
        claim: Claim,
        stage: String,
        payload: String,
    },
    Retry {
        capability: RefinementCapability,
        target: Option<String>,
    },
    Enqueue {
        entry_id: u32,
        priority: i32,
    },
    Priority {
        target: String,
        priority: i32,
    },
    Revert {
        change_id: u64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefinementOutcome {
    Modified,
    Unchanged,
    Deferred,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RefinementDecision {
    pub outcome: RefinementOutcome,
    pub rationale: String,
    pub attribution: Attribution,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeSummary {
    pub senses_added: u32,
    pub definitions_updated: u32,
    pub glosses_updated: u32,
    pub parts_of_speech_updated: u32,
    pub categories_added: u32,
    pub categories_removed: u32,
    pub qualifiers_updated: u32,
    pub regions_updated: u32,
    pub usage_notes_updated: u32,
    pub classification_updated: bool,
}

pub const SOURCE_MUTATION_BLOCKED_REASON: &str = "Unresolved source record requires source reconciliation or entry creation, which this worker does not support";

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobOutcome {
    Blocked,
    Deferred,
    Failed,
    RetryScheduled,
    Cancelled,
    Interrupted,
    Completed,
}

impl RefinementOutcome {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Modified => "modified",
            Self::Unchanged => "unchanged",
            Self::Deferred => "deferred",
        }
    }
}

impl JobOutcome {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Blocked => "blocked",
            Self::Deferred => "deferred",
            Self::Failed => "failed",
            Self::RetryScheduled => "retry_scheduled",
            Self::Cancelled => "cancelled",
            Self::Interrupted => "interrupted",
            Self::Completed => "completed",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, thiserror::Error)]
#[serde(tag = "kind", content = "detail", rename_all = "snake_case")]
pub enum RefinementError {
    #[error("Refinement is available only in a development desktop dictionary")]
    Unavailable,
    #[error("Invalid refinement operation: {0}")]
    Invalid(String),
    #[error("The lexical entry or job changed; reload its current revision")]
    Conflict,
    #[error("Authored lexical content is protected")]
    Protected,
    #[error("Refinement worker paused: {0}")]
    WorkerPaused(String),
    #[error("Dictionary operation failed: {0}")]
    Database(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalEvidence {
    pub provider: String,
    pub query: String,
    pub origin: String,
    pub source_sha256: Option<String>,
    pub fetched_at_unix_seconds: Option<u64>,
    pub entry_count: usize,
    pub truncated: bool,
    #[serde(default)]
    pub records: Vec<ExternalRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remote_records: Vec<ExternalRemoteRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalRecord {
    pub headword: String,
    pub byte_offset: u64,
    pub sense_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalRemoteRecord {
    pub headword: String,
    pub traditional: Option<String>,
    pub sense_key: Option<String>,
    pub definition_origin: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerPhase {
    #[default]
    Stopped,
    Starting,
    Running,
    Stopping,
    Failed,
}

pub const DEFAULT_REFINEMENT_DEADLINE_SECONDS: u32 = 600;
pub const MIN_REFINEMENT_DEADLINE_SECONDS: u32 = 60;
pub const MAX_REFINEMENT_DEADLINE_SECONDS: u32 = 1800;

fn default_refinement_deadline() -> u32 {
    DEFAULT_REFINEMENT_DEADLINE_SECONDS
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerConfig {
    pub enabled_capabilities: Vec<RefinementCapability>,
    pub endpoint: String,
    pub model: String,
    pub key: String,
    pub context_tokens: u32,
    #[serde(default = "default_refinement_deadline")]
    pub deadline_seconds: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerEvent {
    pub timestamp_ms: u64,
    pub stage: String,
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerStatus {
    pub capability: Option<RefinementCapability>,
    pub capability_runs: Vec<CapabilityRunStatus>,
    #[serde(default)]
    pub inference_turn: u32,
    #[serde(default)]
    pub time_to_first_visible_output_ms: Option<u64>,
    #[serde(default)]
    pub reasoning_chars: usize,
    #[serde(default)]
    pub response_bytes: usize,
    #[serde(default)]
    pub attempt_timings: Vec<AttemptTiming>,
    #[serde(default)]
    pub execution_phase_started_at_ms: Option<u64>,
    #[serde(default)]
    pub execution_phase_timings: Vec<ExecutionPhaseTiming>,
    pub model: Option<String>,
    pub context_tokens: Option<u32>,
    #[serde(default)]
    pub deadline_seconds: Option<u32>,
    #[serde(default)]
    pub execution_started_at_ms: Option<u64>,
    pub started_at_ms: Option<u64>,
    pub ended_at_ms: Option<u64>,
    pub phase: WorkerPhase,
    pub target: Option<String>,
    pub headword: Option<String>,
    #[serde(default)]
    pub attempt: Option<u32>,
    #[serde(default)]
    pub attempt_started_at_ms: Option<u64>,
    #[serde(default)]
    pub attempt_tool_calls: u64,
    pub execution_phase: Option<String>,
    pub error: Option<String>,
    pub completed: u64,
    pub deferred: u64,
    pub failed: u64,
    pub tool_calls: u64,
    pub events: Vec<WorkerEvent>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityRunStatus {
    pub capability: RefinementCapability,
    pub completed: u64,
    pub deferred: u64,
    pub failed: u64,
    pub paused_reason: Option<String>,
}

impl CapabilityRunStatus {
    pub fn new(capability: RefinementCapability) -> Self {
        Self {
            capability,
            completed: 0,
            deferred: 0,
            failed: 0,
            paused_reason: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionPhaseTiming {
    pub phase: String,
    pub elapsed_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttemptTiming {
    pub target: String,
    pub outcome: String,
    pub elapsed_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueStateCount {
    pub state: String,
    pub count: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityQueueStatus {
    pub capability: RefinementCapability,
    pub states: Vec<QueueStateCount>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueTotals {
    pub lexical_entries: u64,
    pub raw_records: u64,
    pub eligible_jobs: u64,
    pub refined_entries: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueStatus {
    pub available: bool,
    pub initialized: bool,
    #[serde(default)]
    pub notice: Option<String>,
    #[serde(default)]
    pub states: Vec<QueueStateCount>,
    #[serde(default)]
    pub capability_states: Vec<CapabilityQueueStatus>,
    #[serde(default)]
    pub totals: Option<QueueTotals>,
    #[serde(default)]
    pub difficulty_coverage: Option<VocabularyDifficultyCoverage>,
    pub visual_coverage: Option<crate::dictionary::VisualCoverage>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RefinementStatus {
    pub worker: WorkerStatus,
    pub queue: Option<QueueStatus>,
    pub queue_error: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnqueueRequest {
    pub entry_id: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnqueueResult {
    pub target: String,
}

pub const DEFAULT_HISTORY_PAGE_SIZE: u32 = 10;
pub const MAX_HISTORY_PAGE_SIZE: u32 = 50;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistoryView {
    #[default]
    Attempted,
    Queue,
    Errors,
    Events,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryRequest {
    #[serde(default)]
    pub capability: Option<RefinementCapability>,
    #[serde(default)]
    pub view: HistoryView,
    #[serde(default)]
    pub target: Option<String>,
    pub query: String,
    pub state: Option<String>,
    pub limit: u32,
    #[serde(default)]
    pub offset: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryJob {
    pub target: String,
    pub capability: RefinementCapability,
    pub entry_id: Option<u32>,
    pub sense_id: Option<u32>,
    pub state: String,
    pub attempts: u32,
    pub priority: i32,
    pub simplified: Option<String>,
    pub traditional: Option<String>,
    pub error: Option<String>,
    pub committed_changes: u64,
    pub active_changes: u64,
    pub outcome: Option<RefinementOutcome>,
    pub rationale: Option<String>,
    pub summary: Option<ChangeSummary>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryAttempt {
    pub started_at_ms: u64,
    pub target: String,
    pub attempt: u32,
    pub state: String,
    pub error: Option<String>,
    pub latency_ms: Option<u64>,
    pub outcome: Option<RefinementOutcome>,
    pub rationale: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryChange {
    pub id: u64,
    pub target: String,
    pub entry_id: u32,
    pub previous_revision: u64,
    pub new_revision: u64,
    pub attribution: Attribution,
    pub changes: LexicalChangeSet,
    pub summary: ChangeSummary,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryEvent {
    pub id: u64,
    pub timestamp_ms: u64,
    pub headword: Option<String>,
    pub target: String,
    pub attempt: u32,
    pub stage: String,
    pub payload: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RefinementHistory {
    #[serde(default)]
    pub has_more: bool,
    pub jobs: Vec<HistoryJob>,
    pub attempts: Vec<HistoryAttempt>,
    pub changes: Vec<HistoryChange>,
    pub events: Vec<HistoryEvent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub difficulty_assessment: Option<DifficultyAssessmentDetails>,
}
