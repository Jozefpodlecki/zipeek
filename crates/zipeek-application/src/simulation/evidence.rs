use super::EventPersistence;
use chrono::{DateTime, Utc};
use thiserror::Error;
use zipeek_db::contracts::HistoryRow;
use zipeek_pedagogy::learning::assessment::{
    AssessmentCapability, AssessmentEvidence, ExerciseAssessment, ExerciseOutcome, ExerciseVerdict,
};
use zipeek_pedagogy::learning::{
    EVIDENCE_VERSION, EventId, LearningAttempt, LearningEvent, LearningEventKind, LearningTime,
    RecordingSource,
};
use zipeek_simulator::SimulatorCatalogue;
use zipeek_simulator::{
    Exercise, LearningSubject, SimulatedAttempt, SimulationEvent, SimulationEventKind,
};

fn session_id(seed: u64, ordinal: usize) -> String {
    format!("sim-{seed:016x}-{ordinal:016x}")
}

fn event_time(at: &DateTime<Utc>) -> LearningTime {
    LearningTime {
        utc_ms: at.timestamp_millis(),
        timezone_iana: "UTC".into(),
        offset_minutes: 0,
        local_date: at.format("%Y-%m-%d").to_string(),
    }
}

fn outcome(
    attempt: &SimulatedAttempt,
    catalogue: &SimulatorCatalogue,
) -> Result<ExerciseOutcome, String> {
    let exercise = Exercise::from_slug(attempt.exercise_id).ok_or("Unknown simulated exercise")?;
    let item = catalogue
        .learning_item(attempt)
        .map_err(|error| error.to_string())?;
    let target = catalogue
        .assessed_target(attempt)
        .map_err(|error| error.to_string())?
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Radical {}", attempt.item_index + 1));
    let capability = match attempt.subject {
        LearningSubject::Vocabulary => AssessmentCapability::VocabularyMeaningMatching,
        LearningSubject::Hanzi
            if attempt.qualifying_recognition || attempt.synthetic_context.is_some() =>
        {
            AssessmentCapability::HanziRecognition
        }
        LearningSubject::Hanzi => AssessmentCapability::HanziTyping,
        LearningSubject::Radical => AssessmentCapability::RadicalRecognition,
        LearningSubject::Grammar => AssessmentCapability::GrammarApplication,
    };
    if !exercise.has_assessed_outcome() {
        return Ok(if attempt.correct {
            ExerciseOutcome::Completed
        } else {
            ExerciseOutcome::Skipped
        });
    }
    let mut assessment = ExerciseAssessment::binary(attempt.correct);
    assessment.item_evidence.push(AssessmentEvidence {
        capability,
        target,
        item: Some(item),
        recognition_validated: attempt.qualifying_recognition,
        verdict: if attempt.correct {
            ExerciseVerdict::Correct
        } else {
            ExerciseVerdict::Incorrect
        },
        attempts: 1,
        mistakes: u16::from(!attempt.correct),
        hints: 0,
        assisted: false,
    });
    Ok(ExerciseOutcome::Assessed(assessment))
}

fn encode_practice_event(
    seed: u64,
    event: SimulationEvent<'_>,
    catalogue: &SimulatorCatalogue,
) -> Result<Vec<HistoryRow>, String> {
    let id = session_id(seed, event.sequence.index());
    let completed_at = event_time(&event.occurred_at);
    let activity = match event.kind {
        SimulationEventKind::PracticeCompleted(practice) => {
            let attempts = practice
                .attempts
                .iter()
                .enumerate()
                .map(|(index, attempt)| {
                    Ok(LearningAttempt {
                        id: EventId(format!("{id}:{index}")),
                        exercise_id: attempt.exercise_id.into(),
                        occurred_at: completed_at.clone(),
                        outcome: outcome(attempt, catalogue)?,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            LearningEventKind::Practice { attempts }
        }
        SimulationEventKind::GameCompleted(game) => LearningEventKind::Game(
            catalogue.game_result(seed, event.sequence.index(), &game.result)?,
        ),
    };
    let learning = LearningEvent {
        version: EVIDENCE_VERSION,
        practice_session_id: None,
        id: EventId(id.clone()),
        started_at_ms: Some(event.started_at.timestamp_millis()),
        completed_at,
        source: RecordingSource::Simulator,
        recognition_policy: Default::default(),
        context: None,
        activity,
    };
    Ok(vec![HistoryRow {
        session_id: id,
        evidence: learning.encode().map_err(|error| error.to_string())?,
    }])
}

pub fn encode_study_sets(
    seed: u64,
    at: &DateTime<Utc>,
    catalogue: &SimulatorCatalogue,
) -> Result<Vec<HistoryRow>, String> {
    catalogue
        .study_sets(seed)
        .into_iter()
        .map(|set| {
            let id = format!("study-set:{}", set.id);
            let completed_at = event_time(at);
            let event = LearningEvent {
                version: EVIDENCE_VERSION,
                practice_session_id: None,
                id: EventId(id.clone()),
                started_at_ms: Some(completed_at.utc_ms),
                completed_at,
                source: RecordingSource::Simulator,
                recognition_policy: Default::default(),
                context: None,
                activity: LearningEventKind::StudySet(set),
            };
            Ok(HistoryRow {
                session_id: id,
                evidence: event.encode().map_err(|error| error.to_string())?,
            })
        })
        .collect()
}

#[derive(Debug, Error)]
#[error("Cannot encode simulated event {sequence}: {reason}")]
pub struct EventEncodingError {
    pub sequence: usize,
    pub reason: String,
}

pub fn prepare_event(
    seed: u64,
    event: SimulationEvent<'_>,
    catalogue: &SimulatorCatalogue,
) -> Result<(Vec<HistoryRow>, EventPersistence), EventEncodingError> {
    let sequence = event.sequence.index();
    let rows = encode_practice_event(seed, event, catalogue)
        .map_err(|reason| EventEncodingError { sequence, reason })?;
    let outcome = match event.kind {
        SimulationEventKind::PracticeCompleted(_) => EventPersistence::PracticeRecords(rows.len()),
        SimulationEventKind::GameCompleted(_) => EventPersistence::GameRecords(rows.len()),
    };
    Ok((rows, outcome))
}
