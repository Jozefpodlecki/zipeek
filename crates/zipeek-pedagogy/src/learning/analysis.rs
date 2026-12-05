use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::LearningItem;
use crate::{EvidenceError, RecognitionEvent, RecognitionIdentity, project_recognition};

pub const MAX_ITEM_EVIDENCE_ROWS: usize = 100_000;
pub const ANALYSIS_BATCH_ROWS: usize = 2_048;
pub const ANALYSIS_BATCH_ITEMS: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemEvidence {
    pub item: LearningItem,
    pub events: Vec<RecognitionEvent<LearningItem>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemAnalysis {
    pub item: LearningItem,
    pub accepted_attempts: usize,
    pub supporting_attempts: usize,
    pub needs_review: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
#[serde(tag = "kind", content = "details", rename_all = "snake_case")]
pub enum AnalysisFailure {
    #[error("Invalid recognition analysis batch")]
    InvalidBatch,
    #[error("Invalid recognition item history")]
    InvalidItemHistory,
    #[error("Missing recognition state")]
    MissingState,
    #[error("Recognition projection failed: {0:?}")]
    Projection(EvidenceError),
}

pub fn analyze_recognition_batch(
    as_of_utc_ms: i64,
    items: Vec<ItemEvidence>,
) -> Result<Vec<ItemAnalysis>, AnalysisFailure> {
    let total = items.iter().map(|item| item.events.len()).sum::<usize>();
    let limit = if items.len() == 1 {
        MAX_ITEM_EVIDENCE_ROWS
    } else {
        ANALYSIS_BATCH_ROWS
    };
    if as_of_utc_ms <= 0 || items.is_empty() || items.len() > ANALYSIS_BATCH_ITEMS || total > limit
    {
        return Err(AnalysisFailure::InvalidBatch);
    }
    let mut identities = BTreeSet::new();
    let mut results = Vec::with_capacity(items.len());
    for ItemEvidence { item, events } in items {
        if !item.valid_identity()
            || !identities.insert(item.clone())
            || events.is_empty()
            || events.iter().any(|event| event.character != item)
        {
            return Err(AnalysisFailure::InvalidItemHistory);
        }
        let effective_time = events
            .iter()
            .map(|event| event.occurred_at_utc_ms)
            .max()
            .unwrap_or(as_of_utc_ms)
            .max(as_of_utc_ms);
        let projection = project_recognition(&events, effective_time)
            .map_err(|error| AnalysisFailure::Projection(error))?;
        let state = projection
            .states
            .get(&item)
            .ok_or_else(|| AnalysisFailure::MissingState)?;
        results.push(ItemAnalysis {
            item,
            accepted_attempts: projection.accepted_attempts,
            supporting_attempts: projection.supporting_attempts,
            needs_review: state.needs_review,
        });
    }
    Ok(results)
}
