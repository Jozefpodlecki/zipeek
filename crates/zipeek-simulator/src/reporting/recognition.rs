use std::collections::BTreeSet;

use crate::{
    catalog::Exercise,
    error::ScenarioBuildError,
    scenario::{LearningSubject, Scenario, SimulatedActivity},
};
use zipeek_pedagogy::{
    AssessmentFormat, MistakeAllowance, RecognitionEvent, RecognitionIdentity, SessionEvidence,
};

use crate::scheduling::{QUALIFYING_SESSIONS, rehearsal};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct SimulatedItem {
    subject: LearningSubject,
    index: usize,
}
impl RecognitionIdentity for SimulatedItem {
    fn valid_identity(&self) -> bool {
        matches!(
            self.subject,
            LearningSubject::Vocabulary | LearningSubject::Hanzi
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecognitionProgress {
    pub subject: LearningSubject,
    pub item_index: usize,
    pub qualifying_days: u8,
    pub last_qualifying_date: Option<chrono::NaiveDate>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecognitionProjection {
    pub items: Vec<RecognitionProgress>,
    pub hanzi_stages: [usize; 7],
    pub vocabulary_stages: [usize; 7],
}

pub fn project(scenario: &Scenario) -> Result<RecognitionProjection, ScenarioBuildError> {
    let mut observations = Vec::new();
    let mut seen = BTreeSet::new();
    for (session_index, session) in scenario.sessions.iter().enumerate() {
        if !(scenario.earliest..=scenario.latest).contains(&session.completed_at) {
            return Err(ScenarioBuildError::ObservationOutOfRange);
        }
        let SimulatedActivity::Practice(attempts) = &session.activity else {
            if let SimulatedActivity::Game(game) = &session.activity {
                if !game.is_valid() {
                    return Err(ScenarioBuildError::InvalidGameResult);
                }
            }
            continue;
        };
        for (index, attempt) in attempts.iter().enumerate() {
            let capacity = match attempt.subject {
                LearningSubject::Vocabulary => scenario.configuration.vocabulary_items,
                LearningSubject::Hanzi => scenario.configuration.hanzi_items,
                LearningSubject::Radical => scenario.configuration.radical_items,
                LearningSubject::Grammar => scenario.configuration.grammar_items,
            };
            if attempt.item_index >= capacity {
                return Err(ScenarioBuildError::InvalidItemIndex);
            }
            seen.insert((attempt.subject, attempt.item_index));
            // Optional rehearsals are never eligible for the exact-stage projector.
            // They are scored separately by the synthetic Knowledge Points preview.
            if let Some(context) = attempt.synthetic_context {
                if !scenario.configuration.repeated_practice
                    || attempt.qualifying_recognition
                    || usize::from(context) >= rehearsal::MAX_CONTEXTS_PER_DAY
                {
                    return Err(ScenarioBuildError::InvalidSyntheticRehearsal);
                }
                continue;
            }
            if !matches!(
                attempt.subject,
                LearningSubject::Vocabulary | LearningSubject::Hanzi
            ) {
                continue;
            }
            if attempt.qualifying_recognition
                && (!attempt.correct
                    || !Exercise::from_slug(attempt.exercise_id)
                        .is_some_and(Exercise::can_credit_recognition))
            {
                return Err(ScenarioBuildError::InvalidRecognition);
            }
            observations.push(RecognitionEvent {
                attempt_id: format!("{session_index}:{index}"),
                character: SimulatedItem {
                    subject: attempt.subject,
                    index: attempt.item_index,
                },
                session: SessionEvidence {
                    session_id: session_index.to_string(),
                    completed: true,
                },
                occurred_at_utc_ms: session.completed_at.timestamp_millis(),
                timezone_iana: "UTC".into(),
                timezone_offset_minutes: 0,
                local_date: session.completed_at.format("%Y-%m-%d").to_string(),
                mistake_allowance: MistakeAllowance::Strict,
                policy: Default::default(),
                evaluator_id: attempt.exercise_id.into(),
                assessment_version: "simulation-assessment-1".into(),
                correct: attempt.correct,
                assisted: false,
                format: if attempt.qualifying_recognition {
                    AssessmentFormat::ValidatedChoice {
                        validation_id: "simulation-recognition-1".into(),
                    }
                } else {
                    AssessmentFormat::SupportingOnly
                },
            });
        }
    }
    let projection =
        zipeek_pedagogy::project_recognition(&observations, scenario.latest.timestamp_millis())
            .map_err(|_| ScenarioBuildError::InvalidRecognition)?;
    let mut result = RecognitionProjection {
        items: Vec::new(),
        hanzi_stages: [0; 7],
        vocabulary_stages: [0; 7],
    };
    for (item, state) in projection.states {
        let days = state.streak_days;
        if !(1..=7).contains(&days) {
            return Err(ScenarioBuildError::InvalidRecognitionStreak);
        }
        match item.subject {
            LearningSubject::Hanzi => result.hanzi_stages[days - 1] += 1,
            LearningSubject::Vocabulary => result.vocabulary_stages[days - 1] += 1,
            _ => return Err(ScenarioBuildError::InvalidRecognition),
        }
        let last_qualifying_date = projection
            .days
            .iter()
            .rev()
            .find(|day| day.character == item && day.qualified_at_utc_ms.is_some())
            .and_then(|day| chrono::NaiveDate::parse_from_str(&day.local_date, "%Y-%m-%d").ok());
        result.items.push(RecognitionProgress {
            subject: item.subject,
            item_index: item.index,
            qualifying_days: days as u8,
            last_qualifying_date,
        });
    }
    if result.hanzi_stages != scenario.stage_counts
        || result.vocabulary_stages != scenario.word_stage_counts
    {
        return Err(ScenarioBuildError::StageMismatch);
    }
    for (subject, expected) in [
        (
            LearningSubject::Radical,
            scenario.configuration.radical_items,
        ),
        (
            LearningSubject::Grammar,
            scenario.configuration.grammar_items,
        ),
    ] {
        if seen.iter().filter(|(kind, _)| *kind == subject).count() != expected {
            return Err(ScenarioBuildError::ObservedItemMismatch);
        }
    }
    Ok(result)
}
