use std::{collections::BTreeMap, future::Future};
use thiserror::Error;
use zipeek_db::learning::queries::PRACTICE_ROUND_BATCH_SIZE;
use zipeek_pedagogy::learning::LearningTime;

use super::{
    CompletionDisposition, PracticeSession, SessionStateError, encode_evidence,
    recording::{EvidenceMatch, compare_evidence, compare_fixed_evidence},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EvidenceSubmissionError {
    #[error("Previously recorded Practice evidence conflicts with the saved round")]
    ConflictingEvidence,
    #[error("Learning history is disabled; enable it to submit previously captured evidence")]
    RecordingDisabled,
}

/// Operations supplied by the owner of the session lock. The caller must keep that
/// lock across submission, acknowledgement and any subsequent session removal.
pub trait EvidenceSubmissionPort {
    type Error: From<SessionStateError> + From<EvidenceSubmissionError>;

    fn ensure_current(&self) -> Result<(), Self::Error>;
    fn recording_enabled(&self) -> Result<bool, Self::Error>;
    fn capture_time(&self, timestamp: i64) -> Result<LearningTime, Self::Error>;
    fn persist_record(&self, session: &PracticeSession) -> Result<(), Self::Error>;
    fn practice_round_evidence(
        &self,
        session_id: &str,
        event_ids: Vec<String>,
    ) -> impl Future<Output = Result<BTreeMap<String, String>, Self::Error>>;
    fn event_evidence(&self, id: &str) -> impl Future<Output = Result<Vec<String>, Self::Error>>;
    fn commit(&self, id: &str, evidence: &str) -> impl Future<Output = Result<(), Self::Error>>;
    fn notify_learning_changed(&self);
}

pub async fn submit_incremental<P: EvidenceSubmissionPort>(
    saved: &mut PracticeSession,
    port: &P,
) -> Result<CompletionDisposition, P::Error> {
    if !saved.submits_incrementally() {
        return Ok(CompletionDisposition::NotRecorded);
    }
    let disposition = saved.incremental_disposition()?;
    while saved.acknowledged_through() < saved.current {
        port.ensure_current()?;
        let batch = saved.pending_evidence_batch(PRACTICE_ROUND_BATCH_SIZE)?;
        let end = batch.through;
        let pending = batch.records;
        if !pending.is_empty() {
            let existing = port
                .practice_round_evidence(
                    saved.id.as_str(),
                    pending.iter().map(|(id, _)| id.clone()).collect(),
                )
                .await?;
            port.ensure_current()?;
            let mut recovered = false;
            for (id, evidence) in pending {
                match compare_evidence(existing.get(&id).map(String::as_str), &evidence) {
                    EvidenceMatch::Identical => recovered = true,
                    EvidenceMatch::Conflicting => {
                        return Err(EvidenceSubmissionError::ConflictingEvidence.into());
                    }
                    EvidenceMatch::Missing => {
                        if !port.recording_enabled()? {
                            return Err(EvidenceSubmissionError::RecordingDisabled.into());
                        }
                        port.ensure_current()?;
                        port.commit(&id, &evidence).await?;
                        port.ensure_current()?;
                        port.notify_learning_changed();
                    }
                }
            }
            if recovered {
                port.notify_learning_changed();
            }
        }
        port.ensure_current()?;
        saved.acknowledge_through(end)?;
        port.persist_record(saved)?;
    }
    Ok(disposition)
}

pub async fn submit_completed<P: EvidenceSubmissionPort>(
    saved: &mut PracticeSession,
    port: &P,
) -> Result<CompletionDisposition, P::Error> {
    if saved.submits_incrementally() {
        return submit_incremental(saved, port).await;
    }
    if saved.fixed_evidence_times().is_none() {
        if !port.recording_enabled()? {
            return Ok(CompletionDisposition::NotRecorded);
        }
        saved.capture_fixed_evidence(|timestamp| port.capture_time(timestamp))?;
        port.persist_record(saved)?;
    }
    let evidence = encode_evidence(saved)?;
    if port.recording_enabled()? {
        port.ensure_current()?;
        port.commit(saved.id.as_str(), &evidence).await?;
    } else {
        let existing = port.event_evidence(saved.id.as_str()).await?;
        match compare_fixed_evidence(&existing, &evidence) {
            EvidenceMatch::Identical => (),
            EvidenceMatch::Missing => return Err(EvidenceSubmissionError::RecordingDisabled.into()),
            EvidenceMatch::Conflicting => {
                return Err(EvidenceSubmissionError::ConflictingEvidence.into());
            }
        }
    }
    port.ensure_current()?;
    port.notify_learning_changed();
    Ok(CompletionDisposition::Recorded)
}
