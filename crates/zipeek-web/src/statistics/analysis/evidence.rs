use super::AnalysisError;
use zipeek_application::statistics::{AnalysisResult, analysis_from_manifest, committed_evidence, manifest_entries};
use zipeek_db::learning::{analysis::{EvidenceRevision, EvidenceRow, ManifestEntry, ManifestRow}, queries::LearningQuery};
use zipeek_pedagogy::learning::analysis::ItemEvidence;
use zipeek_services::learning::LearningHistoryRepository;

pub async fn manifest(repository: &LearningHistoryRepository) -> Result<Vec<ManifestEntry>, AnalysisError> {
    let rows = repository.query_rows::<ManifestRow>(LearningQuery::RecognitionManifest).await?;
    Ok(manifest_entries(rows)?)
}

pub async fn current_analysis(repository: &LearningHistoryRepository) -> Result<AnalysisResult, AnalysisError> {
    Ok(analysis_from_manifest(manifest(repository).await?)?)
}

pub async fn committed_batch(repository: &LearningHistoryRepository, revisions: &[EvidenceRevision]) -> Result<Vec<ItemEvidence>, AnalysisError> {
    let rows = repository.query_rows::<EvidenceRow>(LearningQuery::RecognitionEvidence { revisions: revisions.to_vec() }).await?;
    Ok(committed_evidence(rows, revisions)?)
}
