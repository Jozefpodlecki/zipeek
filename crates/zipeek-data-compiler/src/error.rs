use std::result;
use std::{io, path::PathBuf};

use crate::classifiers::{ClassifierDraftError, ClassifierError};
use crate::lookup::HskError;
use crate::refinement::materialization::MaterializationError;
use crate::refinement::workflow::Stage;
use crate::refinement::{CorpusError, ReconciliationError};
use std::fs::TryLockError;
use thiserror::Error;
use zipeek_ai_client::AiClientError;
use zipeek_ai_protocol::tool_calling::ToolContractError;
use zipeek_data_protocol::difficulty::DifficultyError;
use zipeek_data_protocol::visual::VisualError;
use zipeek_data_protocol::{CodecError, IdentityError, ValidationError};

#[derive(Debug, Error)]
pub enum LexicalDraftError {
    #[error(
        "category {id} was not in the supplied active taxonomy candidates; choose a supplied ID or leave category_ids empty"
    )]
    Category { id: u32 },
    #[error(
        "grammar pattern {id} was not in the supplied grammar evidence; choose a supplied ID or leave grammar empty"
    )]
    Grammar { id: u32 },
    #[error(
        "related source {snapshot_id}:{record_id} is duplicated or not among the supplied matching eligible source records"
    )]
    Source { snapshot_id: u32, record_id: u32 },
    #[error("lexical draft violates canonical constraints: {0}")]
    Canonical(#[source] ValidationError),
    #[error("invalid lexical draft: {0}")]
    Shape(&'static str),
    #[error("lexical draft contains a blank or duplicate value in {0}")]
    Field(&'static str),
}

#[derive(Debug, Error)]
pub enum ExampleValidationError {
    #[error("sense_index must identify an existing zero-based sense")]
    Sense,
    #[error("both scripts must contain one supplied simplified/traditional target pair")]
    TargetPair,
    #[error("sentence and translation must not be blank or exceed canonical limits")]
    Text,
    #[error(
        "use separated numeric Pinyin syllables with tone digits 1 through 5; preserve compiler-supplied literal reading tokens"
    )]
    Pinyin,
    #[error("duplicate Chinese example; supply a different original sentence")]
    Duplicate,
    #[error("maximum three proposed examples per entry")]
    Count,
}

#[derive(Debug, Error)]
pub enum ModelDraftError {
    #[error("invalid JSON: {0}")]
    Json(#[source] serde_json::Error),
    #[error("schema mismatch: {0}")]
    Schema(#[source] ToolContractError),
    #[error("typed response mismatch: {0}")]
    Decode(#[source] serde_json::Error),
    #[error(transparent)]
    Lexical(LexicalDraftError),
    #[error(transparent)]
    Classifier(ClassifierDraftError),
    #[error("invalid visual draft: {0}")]
    Visual(#[source] VisualError),
    #[error("missing or blank rationale for metric {metric}")]
    Difficulty { metric: String },
    #[error("invalid example at position {position}: {reason}")]
    Example {
        position: usize,
        #[source]
        reason: ExampleValidationError,
    },
}

impl TryFrom<CompilerError> for ModelDraftError {
    type Error = CompilerError;

    fn try_from(error: CompilerError) -> result::Result<Self, Self::Error> {
        match error {
            CompilerError::StructuredJson(source) => Ok(Self::Json(source)),
            CompilerError::StructuredSchema(source) => Ok(Self::Schema(source)),
            CompilerError::StructuredDecode(source) => Ok(Self::Decode(source)),
            CompilerError::LexicalDraft(source) => Ok(Self::Lexical(source)),
            CompilerError::ClassifierDraft(source) => Ok(Self::Classifier(source)),
            CompilerError::VisualDraft(source) => Ok(Self::Visual(source)),
            CompilerError::DifficultyDraft { metric } => Ok(Self::Difficulty { metric }),
            CompilerError::ExampleDraft { position, reason } => {
                Ok(Self::Example { position, reason })
            }
            other => Err(other),
        }
    }
}

#[derive(Debug, Error)]
pub(crate) enum CompilerError {
    #[error(transparent)]
    Classifier(#[from] ClassifierError),
    #[error(transparent)]
    ClassifierDraft(#[from] ClassifierDraftError),
    #[error(
        "ZIPEEK_AI_MODEL exceeds the canonical 256-byte model provenance limit ({bytes} bytes)"
    )]
    InvalidModelIdentifier { bytes: usize },
    #[error(transparent)]
    Hsk(#[from] HskError),
    #[error("compiler serialization failed: {0}")]
    Serialization(#[source] serde_json::Error),
    #[error("proposal format is invalid or requires explicit workspace upgrade: {0}")]
    ProposalDecode(#[source] serde_json::Error),
    #[error("retained evidence violates the tool contract: {0}")]
    EvidenceContract(#[source] ToolContractError),
    #[error(transparent)]
    Methodology(#[from] DifficultyError),
    #[error(transparent)]
    Visual(#[from] VisualError),
    #[error("invalid visual model draft: {0}")]
    VisualDraft(#[source] VisualError),
    #[error(transparent)]
    Materialization(#[from] MaterializationError),
    #[error("workspace lock unavailable at {path:?}: {source}")]
    WorkspaceLock {
        path: PathBuf,
        #[source]
        source: TryLockError,
    },
    #[error("{path:?}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{path:?}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("{path:?}, line {line}: {source}")]
    JsonLine {
        path: PathBuf,
        line: usize,
        #[source]
        source: serde_json::Error,
    },
    #[error("{path:?}, line {line}: JSONL record exceeds the byte limit")]
    RecordTooLarge { path: PathBuf, line: usize },
    #[error("{path:?}: {source}")]
    Csv {
        path: PathBuf,
        #[source]
        source: csv::Error,
    },
    #[error("{path:?}: invalid data: {reason}")]
    Input { path: PathBuf, reason: String },
    #[error("{path:?}: invalid numbered JSONL batch name")]
    BatchName { path: PathBuf },
    #[error("missing numbered batch {expected:03}.jsonl")]
    BatchGap { expected: usize },
    #[error("{path:?}: expected at least one lexical entry")]
    EmptyBatch { path: PathBuf },
    #[error("{path:?}: lexical batch exceeds {limit} entries")]
    BatchTooLarge { path: PathBuf, limit: usize },
    #[error("{path:?}: expected {expected} source records, found {actual}")]
    RecordCount {
        path: PathBuf,
        expected: u32,
        actual: u32,
    },
    #[error("metadata does not match the required five-source inventory")]
    SourceInventory,
    #[error("{path:?}: catalogue does not match the pinned editorial metadata")]
    CatalogueMismatch { path: PathBuf },
    #[error(
        "metadata.json must not contain entries, omissions, sentences, associations, difficulty or visual data; use the authored sidecars"
    )]
    MetadataContainsRecords,
    #[error("cannot compile an empty dictionary")]
    EmptyDictionary,
    #[error(
        "publication blocked: unreviewed or unaccounted source records or unresolved source licensing; see audit"
    )]
    PublicationBlocked,
    #[error("entry {0} not found")]
    EntryNotFound(u32),
    #[error("{0}")]
    Usage(String),
    #[error("refinement invariant rejected: {0}")]
    RefinementInvariant(String),
    #[error(
        "checkpoint input or version differs at {path:?}, stage {stage:?}; retain the workspace and restore compatible inputs"
    )]
    CheckpointIncompatible { path: PathBuf, stage: Stage },
    #[error("checkpoint is corrupt or not a bounded regular file: {path:?}")]
    CheckpointCorrupt { path: PathBuf },
    #[error("checkpoint cannot be decoded at {path:?}: {source}; the original file is retained")]
    CheckpointDecode {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error(transparent)]
    LexicalDraft(#[from] LexicalDraftError),
    #[error("invalid difficulty draft: missing or blank rationale for metric {metric}")]
    DifficultyDraft { metric: String },
    #[error("invalid example draft at index {position}: {reason}")]
    ExampleDraft {
        position: usize,
        #[source]
        reason: ExampleValidationError,
    },
    #[error("invalid structured JSON: {0}")]
    StructuredJson(#[source] serde_json::Error),
    #[error("invalid structured schema response: {0}")]
    StructuredSchema(#[source] ToolContractError),
    #[error("invalid typed structured response: {0}")]
    StructuredDecode(#[source] serde_json::Error),
    #[error("{stage:?} response rejected after bounded repair: {source}")]
    StructuredResponseRejected {
        stage: Stage,
        #[source]
        source: ModelDraftError,
    },
    #[error(
        "{count} consecutive generated records failed bounded model-output repair; stopping before deferring another record: {source}"
    )]
    RepeatedModelRejections {
        count: usize,
        #[source]
        source: Box<CompilerError>,
    },
    #[error("{stage:?} compiler-owned response schema is invalid: {source}")]
    StructuredContract {
        stage: Stage,
        #[source]
        source: ToolContractError,
    },
    #[error(
        "{stage:?} estimated input exceeds context budget: {estimated} > {limit} tokens ({bytes} bytes); evidence has not been discarded"
    )]
    StructuredBudget {
        stage: Stage,
        estimated: usize,
        limit: usize,
        bytes: usize,
    },
    #[error("{stage:?} exceeded its inference deadline")]
    StructuredDeadline { stage: Stage },
    #[error("{stage:?} inference failed: {source}")]
    StructuredInference {
        stage: Stage,
        #[source]
        source: AiClientError,
    },
    #[error(
        "{stage:?} stopped without final JSON after repair (reasoning_chars={reasoning_chars})"
    )]
    StructuredEmptyStop {
        stage: Stage,
        reasoning_chars: usize,
    },
    #[error("supplementary research failed: {source}")]
    SupplementaryResearch {
        #[source]
        source: AiClientError,
    },
    #[error("invalid refinement source range: start={start}, count={count}")]
    RefinementRange { start: u32, count: u32 },
    #[error("source record {record_id}, planning: {source}")]
    RecordPlanning {
        record_id: u32,
        #[source]
        source: Box<CompilerError>,
    },
    #[error("source record {record_id}, inference: {source}; previous checkpoints retained")]
    RecordInference {
        record_id: u32,
        #[source]
        source: Box<CompilerError>,
    },
    #[error("source record {record_id}, proposal validation: {source}")]
    RecordProposalValidation {
        record_id: u32,
        #[source]
        source: Box<CompilerError>,
    },
    #[error("refinement runtime: {source}")]
    RefinementRuntime {
        #[source]
        source: io::Error,
    },
    #[error("refinement cancelled; completed checkpoints retained")]
    RefinementCancelled,
    #[error(transparent)]
    Reconciliation(#[from] ReconciliationError),
    #[error(transparent)]
    Corpus(#[from] CorpusError),
    #[error(transparent)]
    Ai(#[from] AiClientError),
    #[error(transparent)]
    Identity(#[from] IdentityError),
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Codec(#[from] CodecError),
}

pub(crate) type Result<T> = result::Result<T, CompilerError>;
