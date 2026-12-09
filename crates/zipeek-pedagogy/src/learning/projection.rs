use std::collections::{BTreeMap, BTreeSet};

use super::assessment::{AssessmentCapability, ExerciseOutcome, ExerciseVerdict};
use super::{LearningEvent, LearningEventKind, LearningItem};
use crate::{
    AssessmentFormat, EvidenceError, MistakeAllowance, RecognitionEvent, RecognitionProjection,
    SessionEvidence, project_recognition,
};

pub const PROJECTION_VERSION: u16 = 4;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemProgress {
    pub observations: usize,
    pub correct: usize,
    pub incorrect: usize,
    pub assisted: usize,
    pub last_seen_ms: i64,
    pub capabilities: BTreeSet<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CourseProgress {
    pub total: usize,
    pub encountered: usize,
    pub practised: usize,
    pub recognized: usize,
}

pub fn item_progress(events: &[LearningEvent]) -> BTreeMap<LearningItem, ItemProgress> {
    let mut items = BTreeMap::<LearningItem, ItemProgress>::new();
    let mut seen = BTreeSet::new();
    for event in events {
        if !seen.insert(&event.id) {
            continue;
        }
        if let LearningEventKind::Practice { attempts } = &event.activity {
            for attempt in attempts {
                if let ExerciseOutcome::Assessed(assessment) = &attempt.outcome {
                    for observation in &assessment.item_evidence {
                        let Some(item) = &observation.item else {
                            continue;
                        };
                        let progress = items.entry(item.clone()).or_default();
                        progress.observations += 1;
                        progress.correct +=
                            usize::from(observation.verdict == ExerciseVerdict::Correct);
                        progress.incorrect += usize::from(
                            observation.mistakes > 0
                                || observation.verdict == ExerciseVerdict::Incorrect,
                        );
                        progress.assisted +=
                            usize::from(observation.assisted || observation.hints > 0);
                        progress.last_seen_ms =
                            progress.last_seen_ms.max(attempt.occurred_at.utc_ms);
                        progress
                            .capabilities
                            .insert(super::capability_key(observation.capability).into());
                    }
                }
            }
        }
    }
    items
}

pub fn recognition_events(events: &[LearningEvent]) -> Vec<RecognitionEvent<LearningItem>> {
    let mut result = Vec::new();
    for event in events {
        let LearningEventKind::Practice { attempts } = &event.activity else {
            continue;
        };
        for attempt in attempts {
            let ExerciseOutcome::Assessed(assessment) = &attempt.outcome else {
                continue;
            };
            for (index, observation) in assessment.item_evidence.iter().enumerate() {
                let Some(item) = &observation.item else {
                    continue;
                };
                if !matches!(
                    (item, observation.capability),
                    (
                        LearningItem::Hanzi(_),
                        AssessmentCapability::HanziRecognition
                    ) | (
                        LearningItem::Vocabulary(_),
                        AssessmentCapability::VocabularyMeaningMatching
                    )
                ) {
                    continue;
                }
                let time = &attempt.occurred_at;
                result.push(RecognitionEvent {
                    attempt_id: format!("{}:{index}", attempt.id.0),
                    character: item.clone(),
                    session: SessionEvidence {
                        session_id: event.logical_session_id().0.clone(),
                        completed: true,
                    },
                    occurred_at_utc_ms: time.utc_ms,
                    timezone_iana: time.timezone_iana.clone(),
                    timezone_offset_minutes: time.offset_minutes,
                    local_date: time.local_date.clone(),
                    mistake_allowance: MistakeAllowance::Strict,
                    policy: event.recognition_policy,
                    evaluator_id: attempt.exercise_id.clone(),
                    assessment_version: "learning-evidence-4".into(),
                    correct: observation.verdict == ExerciseVerdict::Correct
                        && observation.mistakes == 0,
                    assisted: observation.assisted
                        || observation.hints > 0
                        || assessment.assisted
                        || assessment.hints > 0,
                    format: if observation.recognition_validated {
                        AssessmentFormat::ValidatedChoice {
                            validation_id: "validated-recognition-1".into(),
                        }
                    } else {
                        AssessmentFormat::SupportingOnly
                    },
                });
            }
        }
    }
    result
}

pub fn project_learning_recognition(
    events: &[LearningEvent],
    as_of_ms: i64,
) -> Result<RecognitionProjection<LearningItem>, EvidenceError> {
    project_recognition(&recognition_events(events), as_of_ms)
}

pub fn course_progress(
    members: impl IntoIterator<Item = LearningItem>,
    items: &BTreeMap<LearningItem, ItemProgress>,
    recognition: &RecognitionProjection<LearningItem>,
) -> CourseProgress {
    let members = members.into_iter().collect::<BTreeSet<_>>();
    let mut result = CourseProgress {
        total: members.len(),
        ..CourseProgress::default()
    };
    for member in members {
        if let Some(item) = items.get(&member) {
            result.encountered += 1;
            result.practised += usize::from(item.observations > 0);
        }
        result.recognized += usize::from(
            recognition
                .states
                .get(&member)
                .is_some_and(|state| state.acquired_at_utc_ms.is_some()),
        );
    }
    result
}
