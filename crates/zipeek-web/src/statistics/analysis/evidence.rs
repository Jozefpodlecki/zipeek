use super::{AnalysisError, AnalysisResult};
use std::collections::{BTreeMap, BTreeSet};
use std::mem::take;

use zipeek_db::learning::{
    analysis::{AnalysisCheckpoint, EvidenceRevision, EvidenceRow, ManifestEntry, ManifestRow},
    queries::LearningQuery,
};
use zipeek_pedagogy::learning::{
    LearningItem,
    analysis::{ANALYSIS_BATCH_ITEMS, ANALYSIS_BATCH_ROWS, ItemAnalysis, ItemEvidence},
};

use zipeek_services::learning::LearningHistoryRepository;

pub async fn manifest(
    repository: &LearningHistoryRepository,
) -> Result<Vec<ManifestEntry>, AnalysisError> {
    let rows = repository
        .query_rows::<ManifestRow>(LearningQuery::RecognitionManifest)
        .await?;
    let mut identities = BTreeSet::new();
    rows.into_iter()
        .map(|row| {
            let entry = row.into_entry().map_err(AnalysisError::InvalidEvidence)?;
            if !identities.insert(entry.revision.item.clone()) {
                return Err(AnalysisError::InvalidEvidence(
                    "Duplicate recognition item".into(),
                ));
            }
            Ok(entry)
        })
        .collect()
}

pub async fn current_analysis(
    repository: &LearningHistoryRepository,
) -> Result<AnalysisResult, AnalysisError> {
    analysis_from_manifest(manifest(repository).await?)
}

pub fn analysis_from_manifest(
    entries: Vec<ManifestEntry>,
) -> Result<AnalysisResult, AnalysisError> {
    let items = entries
        .into_iter()
        .map(|entry| {
            entry
                .checkpoint
                .map(|checkpoint| checkpoint.analysis)
                .ok_or(AnalysisError::EvidenceChanged)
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

pub async fn committed_batch(
    repository: &LearningHistoryRepository,
    revisions: &[EvidenceRevision],
) -> Result<Vec<ItemEvidence>, AnalysisError> {
    let rows = repository
        .query_rows::<EvidenceRow>(LearningQuery::RecognitionEvidence {
            revisions: revisions.to_vec(),
        })
        .await?;
    let mut grouped = BTreeMap::new();
    let expected = revisions
        .iter()
        .map(|revision| (&revision.item, revision))
        .collect::<BTreeMap<_, _>>();
    for row in rows {
        let (fingerprint, event) = row.into_event().map_err(AnalysisError::InvalidEvidence)?;
        let revision = expected.get(&event.character).ok_or_else(|| {
            AnalysisError::InvalidEvidence("Unexpected recognition evidence identity".into())
        })?;
        if fingerprint != revision.fingerprint {
            return Err(AnalysisError::EvidenceChanged);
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
                return Err(AnalysisError::EvidenceChanged);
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
) -> Result<Vec<AnalysisCheckpoint>, AnalysisError> {
    let mut results = BTreeMap::<LearningItem, ItemAnalysis>::new();
    for item in items {
        if results.insert(item.item.clone(), item).is_some() {
            return Err(AnalysisError::Execution("Duplicate analysis result".into()));
        }
    }
    let checkpoints = revisions
        .into_iter()
        .map(|revision| {
            let analysis = results
                .remove(&revision.item)
                .ok_or_else(|| AnalysisError::Execution("Missing analysis result".into()))?;
            let checkpoint = AnalysisCheckpoint { revision, analysis };
            if !checkpoint.valid() {
                return Err(AnalysisError::Execution(
                    "Analysis result does not match its source revision".into(),
                ));
            }
            Ok(checkpoint)
        })
        .collect::<Result<Vec<_>, AnalysisError>>()?;
    if !results.is_empty() {
        return Err(AnalysisError::Execution(
            "Unexpected analysis result".into(),
        ));
    }
    Ok(checkpoints)
}
