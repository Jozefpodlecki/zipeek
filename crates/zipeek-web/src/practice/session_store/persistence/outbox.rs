use std::collections::BTreeMap;

use serde::Deserialize;
use zipeek_db::learning::queries::{LearningQuery, PRACTICE_ROUND_BATCH_SIZE};
use zipeek_services::database::DatabaseService;

use crate::practice::history::{CompletionDisposition, RecordingPreference, encode_evidence, encode_round, recording_preference, round_event_id};
use crate::shared::notifications::Notifications;
use crate::statistics::LearningHistoryRepository;

use super::super::{PracticeSession, PracticeSessionError};
use super::super::inventory::completed_removal_allowed;
use super::PracticeSessionStore;

#[derive(Deserialize)]
struct RecordedRound {
    event_id: String,
    evidence: String,
}

#[derive(Deserialize)]
struct RecordedEvidence {
    evidence: String,
}

impl PracticeSessionStore {
    pub async fn flush_history(
        &self,
        id: &str,
        database: DatabaseService,
        notifications: &Notifications,
    ) -> Result<CompletionDisposition, PracticeSessionError> {
        let store = self.clone();
        let id = id.to_owned();
        let repository = LearningHistoryRepository::new(database);
        let notifications = notifications.clone();
        self.locked(move || async move {
            let mut saved = store.load(&id)?;
            store.submit_incremental(&mut saved, &repository, &notifications).await
        }).await
    }

    pub async fn discard_with_history(
        &self,
        expected: &PracticeSession,
        database: DatabaseService,
        notifications: &Notifications,
    ) -> Result<(), PracticeSessionError> {
        let store = self.clone();
        let expected = expected.clone();
        let repository = LearningHistoryRepository::new(database);
        let notifications = notifications.clone();
        self.locked(move || async move {
            let mut saved = store.load(expected.id.as_str())?;
            if !saved.same_progress_as(&expected) {
                return Err(PracticeSessionError::OutOfDate);
            }
            if saved.is_completed() {
                store.reconcile_observations(&saved)?;
                store.submit_completed(&mut saved, &repository, &notifications).await?;
            } else {
                store.submit_incremental(&mut saved, &repository, &notifications).await?;
            }
            store.ensure_current()?;
            store.discard_locked(&saved)
        }).await
    }

    pub async fn finalize_history(
        &self,
        expected: &PracticeSession,
        database: DatabaseService,
        notifications: &Notifications,
    ) -> Result<CompletionDisposition, PracticeSessionError> {
        let store = self.clone();
        let expected = expected.clone();
        let repository = LearningHistoryRepository::new(database);
        let notifications = notifications.clone();
        self.locked(move || async move {
            let mut saved = store.load(expected.id.as_str())?;
            completed_removal_allowed(&saved, &expected)?;
            store.reconcile_observations(&saved)?;
            let disposition = store.submit_completed(&mut saved, &repository, &notifications).await?;
            store.ensure_current()?;
            store.remove_completed_locked(&saved)?;
            Ok(disposition)
        }).await
    }

    async fn submit_incremental(
        &self,
        saved: &mut PracticeSession,
        repository: &LearningHistoryRepository,
        notifications: &Notifications,
    ) -> Result<CompletionDisposition, PracticeSessionError> {
        if !saved.submits_incrementally() {
            return Ok(CompletionDisposition::NotRecorded);
        }
        saved.validate()?;
        let disposition = if saved.steps[..saved.current].iter().any(|step| step.learning_time.is_some()) {
            CompletionDisposition::Recorded
        } else {
            CompletionDisposition::NotRecorded
        };
        while saved.acknowledged_through() < saved.current {
            self.ensure_current()?;
            let start = saved.acknowledged_through();
            let end = start.saturating_add(PRACTICE_ROUND_BATCH_SIZE).min(saved.current);
            let pending = (start..end)
                .filter(|&index| saved.steps[index].learning_time.is_some())
                .map(|index| Ok((round_event_id(saved, index)?, encode_round(saved, index)?)))
                .collect::<Result<Vec<_>, PracticeSessionError>>()?;
            if !pending.is_empty() {
                let existing = repository.query_rows::<RecordedRound>(LearningQuery::PracticeRoundEvents {
                    session_id: saved.id.to_string(),
                    event_ids: pending.iter().map(|(id, _)| id.clone()).collect(),
                }).await.map_err(|error| PracticeSessionError::Storage(error.to_string()))?
                    .into_iter().map(|row| (row.event_id, row.evidence)).collect::<BTreeMap<_, _>>();
                let mut recovered = false;
                for (id, evidence) in pending {
                    if let Some(recorded) = existing.get(&id) {
                        if recorded != &evidence {
                            return Err(PracticeSessionError::ConflictingEvidence);
                        }
                        recovered = true;
                    } else {
                        self.require_recording()?;
                        self.ensure_current()?;
                        repository.commit(&id, &evidence).await
                            .map_err(|error| PracticeSessionError::Storage(error.to_string()))?;
                        notifications.publish();
                    }
                }
                if recovered {
                    notifications.publish();
                }
            }
            saved.acknowledge_through(end)?;
            self.persist_record(saved)?;
        }
        Ok(disposition)
    }

    async fn submit_completed(
        &self,
        saved: &mut PracticeSession,
        repository: &LearningHistoryRepository,
        notifications: &Notifications,
    ) -> Result<CompletionDisposition, PracticeSessionError> {
        if saved.submits_incrementally() {
            return self.submit_incremental(saved, repository, notifications).await;
        }
        if saved.fixed_evidence_times().is_none() {
            if !self.recording_enabled()? {
                return Ok(CompletionDisposition::NotRecorded);
            }
            saved.capture_fixed_evidence()?;
            self.persist_record(saved)?;
        }
        let evidence = encode_evidence(saved)?;
        if self.recording_enabled()? {
            self.ensure_current()?;
            repository.commit(saved.id.as_str(), &evidence).await
                .map_err(|error| PracticeSessionError::Storage(error.to_string()))?;
        } else {
            let existing = repository.query_rows::<RecordedEvidence>(LearningQuery::Event {
                id: saved.id.to_string(),
            }).await.map_err(|error| PracticeSessionError::Storage(error.to_string()))?;
            match existing.as_slice() {
                [recorded] if recorded.evidence == evidence => (),
                [] => return Err(PracticeSessionError::RecordingDisabled),
                _ => return Err(PracticeSessionError::ConflictingEvidence),
            }
        }
        notifications.publish();
        Ok(CompletionDisposition::Recorded)
    }

    fn recording_enabled(&self) -> Result<bool, PracticeSessionError> {
        Ok(recording_preference(&self.storage).map_err(PracticeSessionError::Storage)? == RecordingPreference::Enabled)
    }

    fn require_recording(&self) -> Result<(), PracticeSessionError> {
        if self.recording_enabled()? { Ok(()) } else { Err(PracticeSessionError::RecordingDisabled) }
    }
}
