use std::collections::BTreeSet;

use chrono::Utc;
use thiserror::Error;
use zipeek_db::{contracts::HistoryRow, learning::queries::LearningQuery};
use zipeek_pedagogy::learning::study_sets::{CharacterStudySet, validate};
use zipeek_pedagogy::learning::{
    EVIDENCE_VERSION, EventId, LearningEvent, LearningEventKind, RecordingError, RecordingSource,
};
use zipeek_services::database::DatabaseService;

use crate::statistics::{
    LearningClock, LearningHistoryError, LearningHistoryRepository, LearningTimeError,
};

const MAX_STUDY_SETS: usize = 4000;

#[derive(Debug, Error)]
pub enum CharacterSetError {
    #[error(transparent)]
    History(#[from] LearningHistoryError),
    #[error(transparent)]
    Recording(#[from] RecordingError),
    #[error(transparent)]
    Clock(#[from] LearningTimeError),
    #[error("{0}")]
    Validation(String),
    #[error("Too many study sets")]
    TooManySets,
    #[error("Existing study-set identity conflicts with this collection")]
    IdentityConflict,
}

#[derive(Clone)]
pub struct CharacterSetRepository(LearningHistoryRepository);

impl CharacterSetRepository {
    pub fn new(database: DatabaseService) -> Self {
        Self(LearningHistoryRepository::new(database))
    }

    pub async fn read(&self) -> Result<Vec<CharacterStudySet>, CharacterSetError> {
        let mut sets = Vec::new();
        let mut seen = BTreeSet::new();
        let mut before = None;

        loop {
            let rows = self
                .0
                .query_rows::<HistoryRow>(LearningQuery::Collections {
                    before: before.clone(),
                })
                .await?;
            if rows.is_empty() {
                break;
            }

            for row in rows {
                let event = LearningEvent::decode(&row.evidence)?;
                before = Some((event.completed_at.utc_ms, event.id.0));
                if let LearningEventKind::StudySet(set) = event.activity {
                    if seen.insert(set.id.clone()) {
                        sets.push(set);
                    }
                }
            }
            if sets.len() > MAX_STUDY_SETS {
                return Err(CharacterSetError::TooManySets);
            }
        }

        validate(&sets).map_err(CharacterSetError::Validation)?;
        Ok(sets)
    }

    pub async fn acquire(
        &self,
        set: CharacterStudySet,
    ) -> Result<Vec<CharacterStudySet>, CharacterSetError> {
        validate(std::slice::from_ref(&set)).map_err(CharacterSetError::Validation)?;
        let id = format!("study-set:{}", set.id);
        let existing = self
            .0
            .query_rows::<HistoryRow>(LearningQuery::Event { id: id.clone() })
            .await?;

        if let Some(row) = existing.into_iter().next() {
            let event = LearningEvent::decode(&row.evidence)?;
            if !matches!(event.activity, LearningEventKind::StudySet(ref saved) if saved == &set) {
                return Err(CharacterSetError::IdentityConflict);
            }
        } else {
            let now = Utc::now().timestamp_millis();
            let event = LearningEvent {
                version: EVIDENCE_VERSION,
                id: EventId(id),
                started_at_ms: Some(now),
                completed_at: LearningClock::capture(now)?,
                source: RecordingSource::Learner,
                context: None,
                activity: LearningEventKind::StudySet(set),
            };
            let evidence = event.encode()?;
            self.0.commit(&event.id.0, &evidence).await?;
        }

        self.read().await
    }
}
