use zipeek_simulator::{
    Exercise, LearningSubject, SimulatedAttempt,
    SimulationEvent, SimulationEventKind,
};

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use zipeek_db::{PracticeOutcomeSummary, contracts::HistoryRow};

use super::{
    identity::SimulatorCatalogue,
};

const MAX_STEPS_PER_SESSION: usize = 400;

fn session_id(seed: u64, ordinal: usize, part: usize) -> String {
    let discriminator = seed ^ 0x7112_0260_0000_0000;
    let ordinal = ordinal as u64;
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        (discriminator >> 32) as u32,
        (discriminator >> 16) as u16,
        discriminator as u16,
        (ordinal >> 32) as u16,
        ((ordinal & 0xffff_ffff) << 16) | (part as u64 & 0xffff),
    )
}

fn item_evidence(
    attempt: &SimulatedAttempt,
    catalogue: &SimulatorCatalogue,
) -> Result<Vec<Value>, String> {
    let capability = match (attempt.subject, attempt.exercise_id) {
        (LearningSubject::Vocabulary, "matching" | "multiple-choice") => "vocabulary_meaning_matching",
        (LearningSubject::Hanzi, "character-builder") => "character_sequence_construction",
        (LearningSubject::Hanzi, "type" | "write-hanzi") => "hanzi_typing",
        _ => return Ok(Vec::new()),
    };
    let Some(target) = catalogue
        .assessed_target(attempt)
        .map_err(|error| error.to_string())?
    else {
        return Ok(Vec::new());
    };
    if target.is_empty() || target.len() > 128 || target.chars().any(char::is_control) {
        return Err("Simulated dictionary assessment target is invalid".to_owned());
    }
    Ok(vec![json!({
        "capability": capability,
        "target": target,
        "verdict": if attempt.correct { "correct" } else { "incorrect" },
        "attempts": 1,
        "mistakes": if attempt.correct { 0 } else { 1 },
        "hints": 0,
        "assisted": false
    })])
}

fn outcome(attempt: &SimulatedAttempt, catalogue: &SimulatorCatalogue) -> Result<Value, String> {
    let exercise = Exercise::from_slug(attempt.exercise_id)
        .ok_or_else(|| format!("Unregistered simulated exercise: {}", attempt.exercise_id))?;
    if exercise.has_assessed_outcome() {
        Ok(json!({"assessed": {
            "verdict": if attempt.correct { "correct" } else { "incorrect" },
            "attempts": 1,
            "mistakes": if attempt.correct { 0 } else { 1 },
            "hints": 0,
            "assisted": false,
            "item_evidence": item_evidence(attempt, catalogue)?
        }}))
    } else if attempt.correct {
        Ok(json!("completed"))
    } else {
        Ok(json!("skipped"))
    }
}

pub fn encode_practice_event(
    seed: u64,
    event: SimulationEvent<'_>,
    catalogue: &SimulatorCatalogue,
) -> Result<Vec<HistoryRow>, String> {
    let SimulationEventKind::PracticeCompleted(practice) = event.kind else {
        return Ok(Vec::new());
    };
    encode_practice_attempts(seed, event.sequence.index(), &event.occurred_at, practice.attempts, catalogue)
}

fn encode_practice_attempts(
    seed: u64,
    ordinal: usize,
    completed_at: &DateTime<Utc>,
    attempts: &[SimulatedAttempt],
    catalogue: &SimulatorCatalogue,
) -> Result<Vec<HistoryRow>, String> {
    let completed_at_ms = u64::try_from(completed_at.timestamp_millis())
        .map_err(|_| "Simulation completion date predates the Unix epoch".to_owned())?;
    let mut rows = Vec::with_capacity(attempts.len().div_ceil(MAX_STEPS_PER_SESSION));
    for (part, chunk) in attempts.chunks(MAX_STEPS_PER_SESSION).enumerate() {
        let id = session_id(seed, ordinal, part);
        let steps = chunk
            .iter()
            .enumerate()
            .map(|(step, attempt)| {
                Ok(json!({
                    "step_id": format!("{id}:{step}"),
                    "exercise_id": attempt.exercise_id,
                    "outcome": outcome(attempt, catalogue)?,
                }))
            })
            .collect::<Result<Vec<Value>, String>>()?;
        let evidence = json!({
            "schema_version": 2,
            "session_id": id,
            "completed_at_ms": completed_at_ms,
            "steps": steps,
        }).to_string();
        if evidence.len() > 512 * 1024 {
            return Err("Simulated Practice evidence exceeds storage size limit".into());
        }
        PracticeOutcomeSummary::from_evidence_rows(std::iter::once((id.as_str(), evidence.as_str())))
            .map_err(|error| format!("Invalid generated Practice evidence: {error}"))?;
        rows.push(HistoryRow { session_id: id, evidence });
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};
    use zipeek_simulator::{SimulatedActivity, SimulatedSession};

    fn encode_practice_session(
        seed: u64,
        ordinal: usize,
        session: &SimulatedSession,
        catalogue: &SimulatorCatalogue,
    ) -> Result<Vec<HistoryRow>, String> {
        let SimulatedActivity::Practice(attempts) = &session.activity else {
            return Ok(Vec::new());
        };
        encode_practice_attempts(seed, ordinal, &session.completed_at, attempts, catalogue)
    }

    #[test]
    fn session_ids_are_distinct_across_ordinals_and_parts() {
        let ids = [
            session_id(711, 0, 0),
            session_id(711, 1, 0),
            session_id(711, 1, 1),
            session_id(712, 1, 0),
        ];
        assert_eq!(ids.iter().collect::<std::collections::BTreeSet<_>>().len(), ids.len());
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn session_id_preserves_high_ordinal_bits() {
        let low = session_id(711, 0, 0);
        let high = session_id(711, (1_u64 << 32) as usize, 0);
        assert_ne!(low, high);
        assert!(high.contains("-0001-"));
    }

    fn catalogue() -> SimulatorCatalogue {
        SimulatorCatalogue::for_tests(vec!["朋友".to_owned()], vec!["学".to_owned()])
    }

    #[test]
    fn practice_sessions_encode_as_valid_stored_evidence() {
        let session = SimulatedSession {
            completed_at: Utc.with_ymd_and_hms(2026, 10, 1, 12, 0, 0).unwrap(),
            activity: SimulatedActivity::Practice(vec![SimulatedAttempt {
                subject: LearningSubject::Hanzi,
                item_index: 0,
                exercise_id: "matching",
                correct: true,
                qualifying_recognition: true,
            }]),
        };
        let records = encode_practice_session(711, 7, &session, &catalogue()).unwrap();
        assert_eq!(records.len(), 1);
        let summary = PracticeOutcomeSummary::from_evidence_rows(
            records.iter().map(|row| (row.session_id.as_str(), row.evidence.as_str())),
        ).unwrap();
        assert_eq!(summary.sessions, 1);
        assert_eq!(summary.scored_steps, 1);
    }

    #[test]
    fn large_sessions_split_into_valid_unique_parts() {
        let attempt = SimulatedAttempt {
            subject: LearningSubject::Vocabulary,
            item_index: 0,
            exercise_id: "type",
            correct: false,
            qualifying_recognition: false,
        };
        let session = SimulatedSession {
            completed_at: Utc.with_ymd_and_hms(2026, 10, 1, 12, 0, 0).unwrap(),
            activity: SimulatedActivity::Practice(vec![attempt; 801]),
        };
        let rows = encode_practice_session(711, 7, &session, &catalogue()).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows.iter().map(|row| &row.session_id).collect::<std::collections::BTreeSet<_>>().len(), 3);
        PracticeOutcomeSummary::from_evidence_rows(
            rows.iter().map(|row| (row.session_id.as_str(), row.evidence.as_str())),
        ).unwrap();
    }


    #[test]
    fn vocabulary_matching_preserves_the_real_dictionary_target() {
        let session = SimulatedSession {
            completed_at: Utc.with_ymd_and_hms(2026, 10, 1, 12, 0, 0).unwrap(),
            activity: SimulatedActivity::Practice(vec![SimulatedAttempt {
                subject: LearningSubject::Vocabulary,
                item_index: 0,
                exercise_id: "matching",
                correct: true,
                qualifying_recognition: true,
            }]),
        };
        let rows = encode_practice_session(711, 7, &session, &catalogue()).unwrap();
        let saved: Value = serde_json::from_str(&rows[0].evidence).unwrap();
        assert_eq!(
            saved["steps"][0]["outcome"]["assessed"]["item_evidence"][0]["target"],
            "朋友",
        );
    }

    #[test]
    fn unknown_vocabulary_index_fails_instead_of_inventing_an_assessment() {
        let attempt = SimulatedAttempt {
            subject: LearningSubject::Vocabulary,
            item_index: 3,
            exercise_id: "matching",
            correct: true,
            qualifying_recognition: true,
        };
        assert!(outcome(&attempt, &catalogue()).is_err());
    }


    #[test]
    fn event_adapter_matches_session_evidence() {
        let session = SimulatedSession {
            completed_at: Utc.with_ymd_and_hms(2026, 10, 1, 12, 0, 0).unwrap(),
            activity: SimulatedActivity::Practice(vec![SimulatedAttempt {
                subject: LearningSubject::Vocabulary,
                item_index: 0,
                exercise_id: "matching",
                correct: true,
                qualifying_recognition: true,
            }]),
        };
        let scenario = zipeek_simulator::Scenario {
            configuration: zipeek_simulator::ScenarioConfiguration::default(),
            sessions: vec![session.clone()],
            stage_counts: [0; 7],
            word_stage_counts: [0; 7],
            earliest: session.completed_at,
            latest: session.completed_at,
            correct_recognitions: 1,
            failed_attempts: 0,
            game_visits: 0,
        };
        let event = scenario.events().next().unwrap();
        assert_eq!(
            encode_practice_event(711, event, &catalogue()).unwrap(),
            encode_practice_session(711, 0, &session, &catalogue()).unwrap(),
        );
    }
    #[test]
    fn games_are_not_misrepresented_as_practice_sessions() {
        let session = SimulatedSession {
            completed_at: Utc.with_ymd_and_hms(2026, 10, 1, 12, 0, 0).unwrap(),
            activity: SimulatedActivity::Game(zipeek_simulator::GameResult {
                game: zipeek_simulator::Game::TimeWeaver,
                style: zipeek_simulator::GameStyle::Recall,
                rounds: 8, correct_rounds: 6, failed_attempts: 2, hints_used: 0,
                elapsed_seconds: 180, completed: true,
            }),
        };
        assert!(encode_practice_session(711, 7, &session, &catalogue()).unwrap().is_empty());
    }
}
