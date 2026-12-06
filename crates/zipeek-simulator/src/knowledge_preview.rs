//! In-memory scoring of explicitly synthetic rehearsal contexts only.
use crate::{
    error::ScenarioBuildError,
    scenario::{LearningSubject, SimulatedActivity, SimulatedSession},
};
use chrono::Datelike;
use std::collections::BTreeMap;
use zipeek_pedagogy::knowledge::{
    AssessmentEvent, AssessmentOutcome, KnowledgeCategory, KnowledgeDimension, KnowledgeEngine,
    KnowledgeEntityId, KnowledgeState, ScoringPolicy,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnowledgePreview {
    pub rows: Vec<KnowledgePreviewRow>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgePreviewRow {
    pub subject: LearningSubject,
    pub items_by_chunks: Vec<usize>,
    pub dimension_count: u16,
    pub required_chunks: u16,
    pub debt_units: usize,
    pub attempts: usize,
    pub successes: usize,
}

impl KnowledgePreviewRow {
    pub fn points(&self) -> f64 {
        let chunks = self
            .items_by_chunks
            .iter()
            .enumerate()
            .map(|(index, count)| index * count)
            .sum::<usize>();
        chunks as f64 / (f64::from(self.required_chunks) * f64::from(self.dimension_count))
    }

    pub fn mastered_items(&self) -> usize {
        self.items_by_chunks[usize::from(self.required_chunks)]
    }
}

pub(super) fn project(
    sessions: &[SimulatedSession],
) -> Result<KnowledgePreview, ScenarioBuildError> {
    let policy = ScoringPolicy::default();
    let engine = KnowledgeEngine::new(policy).map_err(ScenarioBuildError::KnowledgeProjection)?;
    let mut items = BTreeMap::<_, Vec<_>>::new();
    for session in sessions {
        let SimulatedActivity::Practice(attempts) = &session.activity else {
            continue;
        };
        let day = i64::from(session.completed_at.date_naive().num_days_from_ce());
        for attempt in attempts {
            if attempt.synthetic_context.is_some() && attempt.subject != LearningSubject::Radical {
                items
                    .entry((attempt.subject, attempt.item_index))
                    .or_default()
                    .push((day, attempt));
            }
        }
    }
    let mut rows = BTreeMap::new();
    for ((subject, index), attempts) in items {
        let (category, dimension) = match subject {
            LearningSubject::Vocabulary => (
                KnowledgeCategory::Vocabulary,
                KnowledgeDimension::Recognition,
            ),
            LearningSubject::Hanzi => (KnowledgeCategory::Hanzi, KnowledgeDimension::Recognition),
            LearningSubject::Grammar => (
                KnowledgeCategory::Grammar,
                KnowledgeDimension::GrammarPattern,
            ),
            LearningSubject::Radical => continue,
        };
        let entity = KnowledgeEntityId {
            category,
            catalog_key: format!("synthetic:{index}"),
        };
        let mut state = KnowledgeState::new(entity.clone(), dimension, 1);
        let score = state.score(policy);
        let row = rows.entry(subject).or_insert_with(|| KnowledgePreviewRow {
            subject,
            items_by_chunks: vec![0; usize::from(score.required_chunks) + 1],
            dimension_count: score.dimension_count,
            required_chunks: score.required_chunks,
            debt_units: 0,
            attempts: 0,
            successes: 0,
        });
        for (ordinal, (day, attempt)) in attempts.into_iter().enumerate() {
            let Some(context) = attempt.synthetic_context else {
                continue;
            };
            engine
                .apply(
                    &mut state,
                    AssessmentEvent {
                        attempt_id: format!("{ordinal}"),
                        policy_epoch: 1,
                        entity: entity.clone(),
                        dimension,
                        policy_day: day,
                        context_key: Some(format!("fixture:{context}")),
                        reading_key: None,
                        outcome: if attempt.correct {
                            AssessmentOutcome::Correct
                        } else {
                            AssessmentOutcome::Incorrect
                        },
                    },
                )
                .map_err(ScenarioBuildError::KnowledgeProjection)?;
            row.attempts += 1;
            row.successes += usize::from(attempt.correct);
        }
        row.items_by_chunks[usize::from(state.chunks)] += 1;
        row.debt_units += usize::from(state.debt);
    }
    Ok(KnowledgePreview {
        rows: rows.into_values().collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::SimulatedAttempt;
    use chrono::{Duration, TimeZone, Utc};

    #[test]
    fn seven_historical_days_qualify_without_real_waiting() {
        let start = Utc.with_ymd_and_hms(2026, 1, 1, 9, 0, 0).single().unwrap();
        let sessions = (0..7)
            .map(|day| SimulatedSession {
                completed_at: start + Duration::days(day * 2),
                activity: SimulatedActivity::Practice(
                    (0..10)
                        .map(|context| SimulatedAttempt {
                            subject: LearningSubject::Grammar,
                            item_index: 0,
                            exercise_id: "fill-blank",
                            correct: true,
                            qualifying_recognition: false,
                            synthetic_context: Some(context),
                        })
                        .collect(),
                ),
            })
            .collect::<Vec<_>>();
        let preview = project(&sessions).unwrap();
        assert_eq!(preview.rows[0].items_by_chunks[7], 1);
        assert_eq!(preview.rows[0].successes, 70);
        assert_eq!(preview.rows[0].points(), 1.0);
        assert_eq!(preview.rows[0].debt_units, 0);
    }

    #[test]
    fn mastery_failure_and_recovery_use_the_existing_debt_policy() {
        let start = Utc.with_ymd_and_hms(2026, 1, 1, 9, 0, 0).single().unwrap();
        let make_session = |day, count, correct| SimulatedSession {
            completed_at: start + Duration::days(day),
            activity: SimulatedActivity::Practice(
                (0..count)
                    .map(|context| SimulatedAttempt {
                        subject: LearningSubject::Grammar,
                        item_index: 0,
                        exercise_id: "fill-blank",
                        correct,
                        qualifying_recognition: false,
                        synthetic_context: Some(context),
                    })
                    .collect(),
            ),
        };
        let mut sessions = (0..7)
            .map(|day| make_session(day, 10, true))
            .collect::<Vec<_>>();
        sessions.push(make_session(7, 1, false));
        let preview = project(&sessions).unwrap();
        assert_eq!(preview.rows[0].items_by_chunks[6], 1);
        assert_eq!(preview.rows[0].debt_units, 5);
        for day in 8..13 {
            sessions.push(make_session(day, 20, true));
        }
        let preview = project(&sessions).unwrap();
        assert_eq!(preview.rows[0].mastered_items(), 1);
        assert_eq!(preview.rows[0].debt_units, 0);
    }

    #[test]
    fn repeated_contexts_do_not_qualify_and_legacy_attempts_are_excluded() {
        let start = Utc.with_ymd_and_hms(2026, 1, 1, 9, 0, 0).single().unwrap();
        let attempts = (0..30)
            .map(|index| SimulatedAttempt {
                subject: LearningSubject::Vocabulary,
                item_index: 0,
                exercise_id: "matching",
                correct: true,
                qualifying_recognition: index >= 20,
                synthetic_context: (index < 20).then_some(0),
            })
            .collect();
        let preview = project(&[SimulatedSession {
            completed_at: start,
            activity: SimulatedActivity::Practice(attempts),
        }])
        .unwrap();
        assert_eq!(preview.rows[0].items_by_chunks[0], 1);
        assert_eq!(preview.rows[0].attempts, 20);
    }
}
