use std::collections::{BTreeMap, BTreeSet};
use std::mem::take;
use thiserror::Error;
use zipeek_core::WordId;
use zipeek_db::learning::analysis::{
    AnalysisCheckpoint, EvidenceRevision, EvidenceRow, ManifestEntry, ManifestRow,
};
use zipeek_pedagogy::learning::{
    LearningItem,
    analysis::{ANALYSIS_BATCH_ITEMS, ANALYSIS_BATCH_ROWS, ItemAnalysis, ItemEvidence},
};

#[derive(Debug, Error)]
pub enum AnalysisEvidenceError {
    #[error("Invalid committed recognition evidence: {0}")]
    InvalidEvidence(String),
    #[error("Committed recognition evidence changed during analysis; refresh to retry")]
    Changed,
    #[error("Invalid committed recognition evidence: Duplicate recognition item")]
    DuplicateItem,
    #[error("Invalid committed recognition evidence: Unexpected recognition evidence identity")]
    UnexpectedIdentity,
    #[error("Recognition analysis failed: Duplicate analysis result")]
    DuplicateResult,
    #[error("Recognition analysis failed: Missing analysis result")]
    MissingResult,
    #[error("Recognition analysis failed: Analysis result does not match its source revision")]
    RevisionMismatch,
    #[error("Recognition analysis failed: Unexpected analysis result")]
    UnexpectedResult,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnalysisResult {
    pub items: Vec<ItemAnalysis>,
}

impl AnalysisResult {
    pub fn accepted_attempts(&self) -> usize {
        self.items.iter().map(|item| item.accepted_attempts).sum()
    }

    pub fn supporting_attempts(&self) -> usize {
        self.items.iter().map(|item| item.supporting_attempts).sum()
    }

    pub fn review_word_ids(&self) -> impl Iterator<Item = WordId> + '_ {
        self.review_items().filter_map(|item| match item {
            LearningItem::Vocabulary(id) => WordId::try_from(i64::from(*id)).ok(),
            _ => None,
        })
    }

    pub fn review_items(&self) -> impl Iterator<Item = &LearningItem> {
        self.items
            .iter()
            .filter(|item| item.needs_review)
            .map(|item| &item.item)
    }
}

pub fn manifest_entries(rows: Vec<ManifestRow>) -> Result<Vec<ManifestEntry>, AnalysisEvidenceError> {
    let mut identities = BTreeSet::new();
    rows.into_iter()
        .map(|row| {
            let entry = row.into_entry().map_err(AnalysisEvidenceError::InvalidEvidence)?;
            if !identities.insert(entry.revision.item.clone()) {
                return Err(AnalysisEvidenceError::DuplicateItem);
            }
            Ok(entry)
        })
        .collect()
}

pub fn analysis_from_manifest(
    entries: Vec<ManifestEntry>,
) -> Result<AnalysisResult, AnalysisEvidenceError> {
    let items = entries
        .into_iter()
        .map(|entry| {
            entry
                .checkpoint
                .map(|checkpoint| checkpoint.analysis)
                .ok_or(AnalysisEvidenceError::Changed)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(AnalysisResult { items })
}

pub fn pending_batches(entries: &[ManifestEntry]) -> Vec<Vec<EvidenceRevision>> {
    let mut batches = Vec::new();
    let mut batch = Vec::new();
    let mut rows = 0;
    for entry in entries.iter().filter(|entry| entry.checkpoint.is_none()) {
        let count = entry.revision.observation_count;
        if !batch.is_empty()
            && (batch.len() == ANALYSIS_BATCH_ITEMS || rows + count > ANALYSIS_BATCH_ROWS)
        {
            batches.push(take(&mut batch));
            rows = 0;
        }
        batch.push(entry.revision.clone());
        rows += count;
    }
    if !batch.is_empty() {
        batches.push(batch);
    }
    batches
}

pub fn committed_evidence(rows: Vec<EvidenceRow>, revisions: &[EvidenceRevision]) -> Result<Vec<ItemEvidence>, AnalysisEvidenceError> {
    let mut grouped = BTreeMap::new();
    let expected = revisions
        .iter()
        .map(|revision| (&revision.item, revision))
        .collect::<BTreeMap<_, _>>();
    for row in rows {
        let (fingerprint, event) = row.into_event().map_err(AnalysisEvidenceError::InvalidEvidence)?;
        let revision = expected.get(&event.character).ok_or(AnalysisEvidenceError::UnexpectedIdentity)?;
        if fingerprint != revision.fingerprint {
            return Err(AnalysisEvidenceError::Changed);
        }
        grouped
            .entry(event.character.clone())
            .or_insert_with(Vec::new)
            .push(event);
    }
    revisions
        .iter()
        .map(|revision| {
            let events = grouped.remove(&revision.item).unwrap_or_default();
            if events.len() != revision.observation_count {
                return Err(AnalysisEvidenceError::Changed);
            }
            Ok(ItemEvidence {
                item: revision.item.clone(),
                events,
            })
        })
        .collect()
}

pub fn checkpoints(
    revisions: Vec<EvidenceRevision>,
    items: Vec<ItemAnalysis>,
) -> Result<Vec<AnalysisCheckpoint>, AnalysisEvidenceError> {
    let mut results = BTreeMap::<LearningItem, ItemAnalysis>::new();
    for item in items {
        if results.insert(item.item.clone(), item).is_some() {
            return Err(AnalysisEvidenceError::DuplicateResult);
        }
    }
    let checkpoints = revisions
        .into_iter()
        .map(|revision| {
            let analysis = results
                .remove(&revision.item)
                .ok_or(AnalysisEvidenceError::MissingResult)?;
            let checkpoint = AnalysisCheckpoint { revision, analysis };
            if !checkpoint.valid() {
                return Err(AnalysisEvidenceError::RevisionMismatch);
            }
            Ok(checkpoint)
        })
        .collect::<Result<Vec<_>, AnalysisEvidenceError>>()?;
    if !results.is_empty() {
        return Err(AnalysisEvidenceError::UnexpectedResult);
    }
    Ok(checkpoints)
}

#[cfg(test)]
mod tests {
    use super::{AnalysisEvidenceError, analysis_from_manifest, checkpoints, pending_batches};
    use zipeek_db::learning::analysis::{AnalysisCheckpoint, EvidenceRevision, ManifestEntry};
    use zipeek_pedagogy::learning::{LearningItem, analysis::{ANALYSIS_BATCH_ITEMS, ANALYSIS_BATCH_ROWS, ItemAnalysis}};

    fn revision(id: i32, count: usize) -> EvidenceRevision {
        EvidenceRevision { item: LearningItem::Vocabulary(id), fingerprint: "a".repeat(64), observation_count: count }
    }

    fn result(revision: &EvidenceRevision) -> ItemAnalysis {
        ItemAnalysis { item: revision.item.clone(), accepted_attempts: revision.observation_count, supporting_attempts: 0, needs_review: false }
    }

    #[test]
    fn batching_preserves_order_and_excludes_committed_items() {
        let done = revision(1, 1);
        let mut entries = vec![ManifestEntry { checkpoint: Some(AnalysisCheckpoint { analysis: result(&done), revision: done.clone() }), revision: done }];
        for id in 2..=ANALYSIS_BATCH_ITEMS as i32 + 2 {
            entries.push(ManifestEntry { revision: revision(id, 1), checkpoint: None });
        }
        let batches = pending_batches(&entries);
        assert_eq!(batches.len(), 2);
        assert_eq!(batches[0].len(), ANALYSIS_BATCH_ITEMS);
        assert_eq!(batches.concat(), entries[1..].iter().map(|entry| entry.revision.clone()).collect::<Vec<_>>());
    }

    #[test]
    fn oversized_individual_batch_is_isolated() {
        let entries = [ManifestEntry { revision: revision(1, ANALYSIS_BATCH_ROWS + 1), checkpoint: None }, ManifestEntry { revision: revision(2, 1), checkpoint: None }];
        let batches = pending_batches(&entries);
        assert_eq!(batches.len(), 2);
        assert_eq!(batches[0], vec![entries[0].revision.clone()]);
    }

    #[test]
    fn checkpoint_results_require_exact_identity_and_counts() {
        let first = revision(1, 2);
        let second = revision(2, 3);
        let valid = checkpoints(vec![first.clone(), second.clone()], vec![result(&second), result(&first)]).unwrap();
        assert_eq!(valid[0].revision, first);
        assert_eq!(valid[1].revision, second);
        assert!(matches!(checkpoints(vec![first.clone()], vec![result(&first), result(&first)]), Err(AnalysisEvidenceError::DuplicateResult)));
        assert!(matches!(checkpoints(vec![first.clone()], vec![]), Err(AnalysisEvidenceError::MissingResult)));
        assert!(matches!(checkpoints(vec![first.clone()], vec![result(&first), result(&second)]), Err(AnalysisEvidenceError::UnexpectedResult)));
        let mut wrong_count = result(&first);
        wrong_count.accepted_attempts += 1;
        assert!(matches!(checkpoints(vec![first.clone()], vec![wrong_count]), Err(AnalysisEvidenceError::RevisionMismatch)));
        assert!(matches!(analysis_from_manifest(vec![ManifestEntry { revision: first, checkpoint: None }]), Err(AnalysisEvidenceError::Changed)));
    }
}
