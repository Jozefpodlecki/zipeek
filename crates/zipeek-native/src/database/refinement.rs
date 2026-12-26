use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zipeek_db::native::refinement::VisualResearch;
use zipeek_db::refinement::*;

use super::NativeDatabase;

#[derive(Deserialize, Serialize)]
pub struct EntryHeader {
    pub id: u32,
    pub simplified: String,
    pub traditional: String,
    pub pinyin: String,
    pub pinyin_numeric: String,
    pub hsk2_level: Option<u8>,
    pub hsk3_level: Option<u8>,
    pub frequency_rank: Option<u32>,
    pub kind: String,
    pub expression_subtype: Option<String>,
    pub literal_gloss: Option<String>,
    pub origin: Option<String>,
    pub story: Option<String>,
    pub review_status: String,
    pub hanzi_count: u16,
    pub character_count: u16,
    pub revision: u64,
}

#[derive(Deserialize, Serialize)]
pub struct AttachedRawRecord {
    pub snapshot_id: u32,
    pub record_id: u32,
    pub source_line_number: Option<u32>,
    pub raw_content: String,
    pub content_sha256: String,
    pub filename: String,
    pub attribution: Option<String>,
    pub license: Option<String>,
}

#[derive(Deserialize, Serialize)]
pub struct LexicalForm {
    entry_id: u32,
    form_order: i32,
    kind: String,
    simplified: String,
    traditional: String,
    pinyin: String,
    hsk2_level: Option<u8>,
    hsk3_level: Option<u8>,
}

#[derive(Deserialize, Serialize)]
pub struct LexicalRelation {
    entry_id: u32,
    sense_id: Option<u32>,
    relation_order: i32,
    kind: String,
    target_entry_id: u32,
    target_sense_id: Option<u32>,
}

#[derive(Deserialize, Serialize)]
pub struct EntryEvidence {
    pub entry: EntryHeader,
    pub evidence: Vec<AttachedRawRecord>,
    pub senses: Vec<SenseRevision>,
    forms: Vec<LexicalForm>,
    relations: Vec<LexicalRelation>,
}

#[derive(Deserialize, Serialize)]
struct LexicalSearchResult {
    id: u32,
    simplified: String,
    traditional: String,
    pinyin_numeric: String,
    kind: String,
}

#[derive(Deserialize, Serialize)]
struct CategorySearchResult {
    id: u32,
    slug: String,
    label: String,
    description: Option<String>,
    parent_id: Option<u32>,
    parent_label: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct GrammarSearchResult {
    id: i32,
    label: String,
    explanation: Option<String>,
}

#[derive(Clone, Copy)]
pub enum ResearchQuery {
    Entries,
    Categories,
    Grammar,
}

impl NativeDatabase {
    async fn refinement_result<T: DeserializeOwned>(
        &self,
        request: RefinementRequest,
    ) -> Result<T, RefinementError> {
        let value = self.refinement(request).await?;
        serde_json::from_value(value).map_err(|error| RefinementError::Database(error.to_string()))
    }

    pub async fn initialize_refinement(&self) -> Result<(), RefinementError> {
        self.refinement(RefinementRequest::Initialize)
            .await
            .map(|_| ())
    }

    pub async fn prepare_difficulty_refinement(&self) -> Result<(), RefinementError> {
        self.refinement(RefinementRequest::PrepareDifficulty)
            .await
            .map(|_| ())
    }
    pub async fn prepare_visual_refinement(&self) -> Result<(), RefinementError> {
        self.refinement(RefinementRequest::PrepareVisual)
            .await
            .map(|_| ())
    }

    pub async fn visual_research(&self, claim: &Claim) -> Result<VisualResearch, RefinementError> {
        self.refinement_result(RefinementRequest::VisualResearch {
            claim: claim.clone(),
        })
        .await
    }

    pub async fn commit_visual_refinement(
        &self,
        claim: &Claim,
        input_sha256: String,
        draft: VisualAssessmentDraft,
        attribution: Attribution,
        latency_ms: u64,
    ) -> Result<(), RefinementError> {
        self.refinement(RefinementRequest::CommitVisual {
            claim: claim.clone(),
            input_sha256,
            draft,
            attribution,
            latency_ms,
        })
        .await
        .map(|_| ())
    }

    pub async fn difficulty_research(
        &self,
        claim: &Claim,
    ) -> Result<DifficultyResearch, RefinementError> {
        self.refinement_result(RefinementRequest::DifficultyResearch {
            claim: claim.clone(),
        })
        .await
    }

    pub async fn commit_difficulty_refinement(
        &self,
        claim: &Claim,
        input_sha256: String,
        drafts: DifficultyMetricDrafts,
        attribution: Attribution,
        latency_ms: u64,
    ) -> Result<(), RefinementError> {
        self.refinement(RefinementRequest::CommitDifficulty {
            claim: claim.clone(),
            input_sha256,
            drafts,
            attribution,
            latency_ms,
        })
        .await
        .map(|_| ())
    }

    pub async fn refinement_queue(&self) -> Result<QueueStatus, RefinementError> {
        self.refinement_result(RefinementRequest::Status).await
    }

    pub async fn claim_refinement(
        &self,
        capability: RefinementCapability,
        max_attempts: u32,
    ) -> Result<Option<Claim>, RefinementError> {
        self.refinement_result(RefinementRequest::Claim {
            capability,
            max_attempts,
        })
        .await
    }

    pub async fn refinement_entry(&self, entry_id: u32) -> Result<EntryEvidence, RefinementError> {
        self.refinement_result(RefinementRequest::Entry { entry_id })
            .await
    }

    pub async fn claim_refinement_entry(
        &self,
        capability: RefinementCapability,
        max_attempts: u32,
        entry_id: u32,
    ) -> Result<Option<Claim>, RefinementError> {
        self.refinement_result(RefinementRequest::ClaimEntry {
            capability,
            max_attempts,
            entry_id,
        })
        .await
    }

    pub async fn enqueue_refinement(
        &self,
        entry_id: u32,
        priority: i32,
    ) -> Result<EnqueueResult, RefinementError> {
        self.refinement(RefinementRequest::Prepare).await?;
        self.refinement_result(RefinementRequest::Enqueue { entry_id, priority })
            .await
    }

    pub async fn refinement_history(
        &self,
        request: HistoryRequest,
    ) -> Result<RefinementHistory, RefinementError> {
        self.refinement_result(RefinementRequest::History { request })
            .await
    }

    pub async fn record_refinement_event(
        &self,
        claim: &Claim,
        stage: &str,
        payload: String,
    ) -> Result<(), RefinementError> {
        self.refinement(RefinementRequest::Event {
            claim: claim.clone(),
            stage: stage.into(),
            payload,
        })
        .await
        .map(|_| ())
    }

    pub async fn commit_refinement(
        &self,
        claim: &Claim,
        changes: LexicalChangeSet,
        attribution: Attribution,
        latency_ms: u64,
    ) -> Result<(), RefinementError> {
        self.refinement(RefinementRequest::Commit {
            claim: claim.clone(),
            changes,
            attribution,
            latency_ms,
        })
        .await
        .map(|_| ())
    }

    pub async fn finish_refinement(
        &self,
        claim: &Claim,
        state: JobOutcome,
        decision: Option<RefinementDecision>,
        error: Option<String>,
        retry_after_ms: u64,
        latency_ms: u64,
    ) -> Result<JobOutcome, RefinementError> {
        self.refinement_result(RefinementRequest::Finish {
            claim: claim.clone(),
            state,
            decision,
            error,
            retry_after_ms,
            latency_ms,
        })
        .await
    }

    pub async fn research_dictionary(
        &self,
        kind: ResearchQuery,
        query: String,
    ) -> Result<Value, RefinementError> {
        if query.trim().is_empty()
            || query.chars().count() > 128
            || query.chars().any(char::is_control)
        {
            return Err(RefinementError::Invalid(
                "Research query must contain 1–128 characters without control characters".into(),
            ));
        }
        match kind {
            ResearchQuery::Entries => {
                let rows: Vec<LexicalSearchResult> = self
                    .refinement_result(RefinementRequest::Search { query })
                    .await?;
                serde_json::to_value(rows)
            }
            ResearchQuery::Categories => {
                let rows: Vec<CategorySearchResult> = self
                    .refinement_result(RefinementRequest::Categories { query })
                    .await?;
                serde_json::to_value(rows)
            }
            ResearchQuery::Grammar => {
                let rows: Vec<GrammarSearchResult> = self
                    .refinement_result(RefinementRequest::Grammar { query })
                    .await?;
                serde_json::to_value(rows)
            }
        }
        .map_err(|error| RefinementError::Database(error.to_string()))
    }
}
