use super::{SimulatorTaskController, run::yield_to_browser};
use crate::simulator::engine::SimulatorCatalogue;
use crate::simulator::engine::encode_practice_event;
use crate::simulator::engine::encode_study_sets;
use crate::simulator::engine::session_id;
use crate::statistics::LearningHistoryRepository;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;
use zipeek_db::{
    contracts::HistoryRow,
    learning::{
        normalized_rows,
        projection::{RecognitionRow, project_rows},
        queries::{AuditEntity, LearningQuery},
    },
};
use zipeek_pedagogy::learning::assessment::ExerciseOutcome;
use zipeek_pedagogy::learning::{LearningEvent, LearningEventKind, LearningItem};
use zipeek_services::database::DatabaseService;
use zipeek_simulator::{CancellationToken, Scenario};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RecordingVerificationError {
    #[error("Simulation stopped")]
    Cancelled,
    #[error("Cannot read saved learning evidence: {0}")]
    Read(String),
    #[error("Cannot reconstruct generated event {sequence}: {reason}")]
    Encoding { sequence: usize, reason: String },
    #[error("Saved event {session_id} is missing")]
    Missing { session_id: String },
    #[error("Saved {entity:?} record {record_id} differs from generated evidence")]
    Altered {
        entity: AuditEntity,
        record_id: String,
    },
    #[error("Unexpected saved record {session_id}")]
    Unexpected { session_id: String },
    #[error("Duplicate saved record {session_id}")]
    Duplicate { session_id: String },
    #[error("{entity:?} verification expected {expected} records but confirmed {actual}")]
    CountMismatch {
        entity: AuditEntity,
        expected: usize,
        actual: usize,
    },
    #[error(
        "Recognition distribution differs for {domain}: expected {expected:?}, saved {actual:?}"
    )]
    Recognition {
        domain: String,
        expected: [usize; 7],
        actual: [usize; 7],
    },
    #[error("Stats aggregate {metric} differs: expected {expected}, actual {actual}")]
    Stats {
        metric: String,
        expected: usize,
        actual: usize,
    },
}

#[derive(Clone, Copy, Debug, Default)]
pub struct VerificationReport {
    pub events: usize,
    pub attempts: usize,
    pub observations: usize,
    pub games: usize,
    pub sets: usize,
    pub projections: usize,
}
#[derive(Deserialize)]
struct StoredRecord {
    record_id: String,
    record: String,
}

fn expected_event(
    scenario: &Scenario,
    catalogue: &SimulatorCatalogue,
    seed: u64,
    sets: &BTreeMap<String, HistoryRow>,
    indices: &BTreeMap<String, usize>,
    id: &str,
) -> Result<HistoryRow, RecordingVerificationError> {
    if let Some(row) = sets.get(id) {
        return Ok(row.clone());
    }
    let sequence = *indices
        .get(id)
        .ok_or_else(|| RecordingVerificationError::Unexpected {
            session_id: id.into(),
        })?;
    let event =
        scenario
            .events()
            .nth(sequence)
            .ok_or_else(|| RecordingVerificationError::Missing {
                session_id: id.into(),
            })?;
    encode_practice_event(seed, event, catalogue)
        .map_err(|reason| RecordingVerificationError::Encoding { sequence, reason })?
        .into_iter()
        .next()
        .ok_or_else(|| RecordingVerificationError::Missing {
            session_id: id.into(),
        })
}

fn recognition_inputs(
    event: &LearningEvent,
    result: &mut BTreeMap<LearningItem, Vec<RecognitionRow>>,
) -> Result<(), RecordingVerificationError> {
    let LearningEventKind::Practice { attempts } = &event.activity else {
        return Ok(());
    };
    for attempt in attempts {
        let ExerciseOutcome::Assessed(assessment) = &attempt.outcome else {
            continue;
        };
        for (index, observation) in assessment.item_evidence.iter().enumerate() {
            let Some(item) = &observation.item else {
                continue;
            };
            if !matches!(item, LearningItem::Vocabulary(_) | LearningItem::Hanzi(_)) {
                continue;
            }
            if !matches!(observation.capability,zipeek_pedagogy::learning::assessment::AssessmentCapability::HanziRecognition|zipeek_pedagogy::learning::assessment::AssessmentCapability::VocabularyMeaningMatching){continue;}
            let serialize_error =
                |error: serde_json::Error| RecordingVerificationError::Read(error.to_string());
            result
                .entry(item.clone())
                .or_default()
                .push(RecognitionRow {
                    assisted: observation.assisted
                        || observation.hints > 0
                        || assessment.assisted
                        || assessment.hints > 0,
                    observation_id: format!("{}:{index}", attempt.id.0),
                    event_id: event.id.0.clone(),
                    exercise_id: attempt.exercise_id.clone(),
                    time_json: serde_json::to_string(&attempt.occurred_at)
                        .map_err(serialize_error)?,
                    details_json: serde_json::to_string(observation).map_err(serialize_error)?,
                });
        }
    }
    Ok(())
}

pub async fn verify(
    scenario: &Scenario,
    catalogue: &SimulatorCatalogue,
    seed: u64,
    cancellation: &CancellationToken,
    controller: &SimulatorTaskController,
    database: &DatabaseService,
) -> Result<VerificationReport, RecordingVerificationError> {
    let sets = encode_study_sets(seed, &scenario.earliest, catalogue)
        .map_err(|error| RecordingVerificationError::Read(error.to_string()))?
        .into_iter()
        .map(|row| (row.session_id.clone(), row))
        .collect::<BTreeMap<_, _>>();
    let indices = scenario
        .sessions
        .iter()
        .enumerate()
        .map(|(index, _)| (session_id(seed, index), index))
        .collect::<BTreeMap<_, _>>();
    let mut counts = BTreeMap::<AuditEntity, usize>::new();
    let mut expected_counts = BTreeMap::<AuditEntity, usize>::new();
    let mut recognition = BTreeMap::<LearningItem, Vec<RecognitionRow>>::new();
    let mut expected_assessed = 0;
    let mut expected_correct = 0;
    let mut visited_events = BTreeSet::new();
    for entity in [
        AuditEntity::Events,
        AuditEntity::Attempts,
        AuditEntity::Observations,
        AuditEntity::Games,
        AuditEntity::StudySets,
    ] {
        let mut after = None;
        let mut cached_id = String::new();
        let mut cached_rows = BTreeMap::<String, Value>::new();
        loop {
            if cancellation.is_cancelled() {
                return Err(RecordingVerificationError::Cancelled);
            }
            let page = LearningHistoryRepository::new(database.clone())
                .query(LearningQuery::Audit {
                    entity,
                    after: after.clone(),
                })
                .await
                .map_err(|error| RecordingVerificationError::Read(error.to_string()))?;
            if page.is_empty() {
                break;
            }
            for value in page {
                let row: StoredRecord = serde_json::from_value(value)
                    .map_err(|error| RecordingVerificationError::Read(error.to_string()))?;
                if after
                    .as_ref()
                    .is_some_and(|previous| previous >= &row.record_id)
                {
                    return Err(RecordingVerificationError::Duplicate {
                        session_id: row.record_id,
                    });
                }
                after = Some(row.record_id.clone());
                let actual: Value = serde_json::from_str(&row.record)
                    .map_err(|error| RecordingVerificationError::Read(error.to_string()))?;
                let parent = actual["event_id"].as_str().ok_or_else(|| {
                    RecordingVerificationError::Read("Missing normalized parent identity".into())
                })?;
                if cached_id != parent {
                    let generated =
                        expected_event(scenario, catalogue, seed, &sets, &indices, parent)?;
                    let normalized = normalized_rows(&generated.session_id, &generated.evidence)
                        .map_err(|error| RecordingVerificationError::Read(error.to_string()))?;
                    if entity == AuditEntity::Events {
                        visited_events.insert(parent.to_owned());
                        let event = LearningEvent::decode(&generated.evidence)
                            .map_err(|error| RecordingVerificationError::Read(error.to_string()))?;
                        recognition_inputs(&event, &mut recognition)?;
                        for (kind, record) in &normalized {
                            *expected_counts.entry(*kind).or_default() += 1;
                            if *kind == AuditEntity::Attempts {
                                expected_assessed += usize::from(record["assessed"] == true);
                                expected_correct += usize::from(record["correct"] == true);
                            }
                        }
                    }
                    cached_id = parent.into();
                    cached_rows = normalized
                        .into_iter()
                        .filter(|(kind, _)| *kind == entity)
                        .map(|(_, record)| {
                            let key = record[entity.key()].as_str().unwrap_or_default().to_owned();
                            (key, record)
                        })
                        .collect();
                }
                let expected = cached_rows.get(&row.record_id).ok_or_else(|| {
                    RecordingVerificationError::Unexpected {
                        session_id: row.record_id.clone(),
                    }
                })?;
                if expected != &actual {
                    return Err(RecordingVerificationError::Altered {
                        entity,
                        record_id: row.record_id,
                    });
                }
                *counts.entry(entity).or_default() += 1;
            }
            controller.publish(
                96,
                super::SimulatorStage::Verifying,
                format!("Checking {entity:?}"),
            );
            yield_to_browser().await;
        }
        let expected = if entity == AuditEntity::Events {
            indices.len() + sets.len()
        } else {
            *expected_counts.get(&entity).unwrap_or(&0)
        };
        let actual = *counts.get(&entity).unwrap_or(&0);
        if actual != expected {
            return Err(RecordingVerificationError::CountMismatch {
                entity,
                expected,
                actual,
            });
        }
    }
    for id in indices.keys().chain(sets.keys()) {
        if !visited_events.contains(id) {
            return Err(RecordingVerificationError::Missing {
                session_id: id.clone(),
            });
        }
    }
    let mut hanzi = [0usize; 7];
    let mut vocabulary = [0usize; 7];
    for (index, (item, rows)) in recognition.into_iter().enumerate() {
        if cancellation.is_cancelled() {
            return Err(RecordingVerificationError::Cancelled);
        }
        let values = project_rows(&item, rows, scenario.latest.timestamp_millis())
            .map_err(|error| RecordingVerificationError::Read(error.to_string()))?;
        let stage = values[2]
            .as_u64()
            .ok_or_else(|| RecordingVerificationError::Read("Invalid recognition stage".into()))?
            as usize;
        if (1..=7).contains(&stage) {
            match item {
                LearningItem::Hanzi(_) => hanzi[stage - 1] += 1,
                LearningItem::Vocabulary(_) => vocabulary[stage - 1] += 1,
                _ => {}
            }
        }
        if index % 128 == 127 {
            yield_to_browser().await;
        }
    }
    for (domain, expected, actual) in [
        ("hanzi", scenario.stage_counts, hanzi),
        ("vocabulary", scenario.word_stage_counts, vocabulary),
    ] {
        if expected != actual {
            return Err(RecordingVerificationError::Recognition {
                domain: domain.into(),
                expected,
                actual,
            });
        }
    }
    let saved = LearningHistoryRepository::new(database.clone())
        .query(LearningQuery::Recognition {
            as_of_ms: scenario.latest.timestamp_millis(),
        })
        .await
        .map_err(|error| RecordingVerificationError::Read(error.to_string()))?;
    let mut projected = 0;
    for (domain, expected) in [("hanzi", hanzi), ("vocabulary", vocabulary)] {
        let mut actual = [0usize; 7];
        for row in &saved {
            if row["domain"] == domain {
                let stage = row["stage"].as_u64().unwrap_or(0) as usize;
                let count = row["items"].as_u64().unwrap_or(0) as usize;
                if (1..=7).contains(&stage) {
                    actual[stage - 1] += count;
                    projected += count;
                }
            }
        }
        if expected != actual {
            return Err(RecordingVerificationError::Recognition {
                domain: domain.into(),
                expected,
                actual,
            });
        }
    }
    let totals = LearningHistoryRepository::new(database.clone())
        .query(LearningQuery::Overview {
            period: Default::default(),
        })
        .await
        .map_err(|error| RecordingVerificationError::Read(error.to_string()))?;
    let totals = totals
        .first()
        .ok_or_else(|| RecordingVerificationError::Read("Stats did not return totals".into()))?;
    for (metric, expected) in [
        ("sessions", scenario.sessions.len() - scenario.game_visits),
        (
            "attempts",
            *counts.get(&AuditEntity::Attempts).unwrap_or(&0),
        ),
        ("assessed", expected_assessed),
        ("correct", expected_correct),
        ("games", scenario.game_visits),
        ("study_sets", sets.len()),
    ] {
        let actual = totals[metric].as_u64().ok_or_else(|| {
            RecordingVerificationError::Read(format!("Missing Stats aggregate {metric}"))
        })? as usize;
        if expected != actual {
            return Err(RecordingVerificationError::Stats {
                metric: metric.into(),
                expected,
                actual,
            });
        }
    }
    Ok(VerificationReport {
        events: *counts.get(&AuditEntity::Events).unwrap_or(&0),
        attempts: *counts.get(&AuditEntity::Attempts).unwrap_or(&0),
        observations: *counts.get(&AuditEntity::Observations).unwrap_or(&0),
        games: scenario.game_visits,
        sets: sets.len(),
        projections: projected,
    })
}
