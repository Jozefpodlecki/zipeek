use super::learning::NativeLearningRepository;
use super::{Environment, Parameters, StorageLocation};
use crate::learning::queries::{LearningQuery, ReportingPeriod};
use serde_json::json;
use zipeek_pedagogy::learning::assessment::*;
use zipeek_pedagogy::learning::*;

fn time(day: usize, hour: i64) -> LearningTime {
    let local_date = format!("2026-11-{:02}", day + 1);
    let utc_ms = zipeek_pedagogy::local_day_number(&local_date).unwrap() * DAY_MS
        + hour * 3_600_000;
    LearningTime {
        utc_ms,
        timezone_iana: "UTC".into(),
        offset_minutes: 0,
        local_date,
    }
}

fn practice(day: usize, slot: usize) -> LearningEvent {
    let id = format!("fixture-{day}-{slot}");
    let at = time(day, [8, 14, 20][slot]);
    let count = [4, 3, 3][slot];
    let attempts = (0..count)
        .map(|index| {
            let mut result = ExerciseAssessment::binary(true);
            result.item_evidence.push(AssessmentEvidence {
                capability: AssessmentCapability::HanziRecognition,
                target: "水".into(),
                item: Some(LearningItem::Hanzi('水')),
                recognition_validated: true,
                verdict: ExerciseVerdict::Correct,
                attempts: 1,
                mistakes: 0,
                hints: 0,
                assisted: false,
            });
            LearningAttempt {
                id: EventId(format!("{id}:{index}")),
                exercise_id: "matching".into(),
                occurred_at: at.clone(),
                outcome: ExerciseOutcome::Assessed(result),
            }
        })
        .collect();
    LearningEvent {
        version: EVIDENCE_VERSION,
        id: EventId(id),
        started_at_ms: Some(at.utc_ms),
        completed_at: at,
        source: RecordingSource::Learner,
        context: None,
        activity: LearningEventKind::Practice { attempts },
    }
}

#[test]
fn recording_is_atomic_idempotent_and_queries_normalized_evidence() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();
    repository.initialize().unwrap();

    let empty = repository
        .query(LearningQuery::Overview {
            period: ReportingPeriod::default(),
        })
        .unwrap();
    assert_eq!(empty[0]["sessions"], 0);

    let event = practice(0, 0);
    let evidence = event.encode().unwrap();
    repository.record(&event.id.0, &evidence).unwrap();
    repository.record(&event.id.0, &evidence).unwrap();

    let rows = repository
        .query(LearningQuery::Overview {
            period: ReportingPeriod::default(),
        })
        .unwrap();
    assert_eq!(rows[0]["sessions"], 1);
    assert_eq!(rows[0]["attempts"], 4);
    assert_eq!(rows[0]["correct"], 4);
    assert_eq!(rows[0]["items"], 1);

    let mut conflicting = event.clone();
    conflicting.context = Some("changed".into());
    assert!(repository
        .record(&event.id.0, &conflicting.encode().unwrap())
        .is_err());

    let history = repository
        .query(LearningQuery::History {
            period: ReportingPeriod::default(),
            before: None,
        })
        .unwrap();
    assert_eq!(history[0]["evidence"], evidence);

    let item = repository
        .query(LearningQuery::ItemEvidence {
            domain: "hanzi".into(),
            item_id: "水".into(),
            before: None,
        })
        .unwrap();
    assert_eq!(item.len(), 4);

    let outside = repository
        .query(LearningQuery::Overview {
            period: ReportingPeriod {
                start_ms: Some(time(1, 0).utc_ms),
                end_ms: None,
            },
        })
        .unwrap();
    assert_eq!(outside[0]["sessions"], 0);

    repository.erase().unwrap();
    assert_eq!(
        repository
            .query(LearningQuery::Overview {
                period: Default::default(),
            })
            .unwrap()[0]["sessions"],
        0
    );
}

#[test]
fn seven_day_projection_is_reconstructed_and_expired_streaks_are_reported() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();

    for day in 0..7 {
        for slot in 0..3 {
            let event = practice(day, slot);
            repository.record(&event.id.0, &event.encode().unwrap()).unwrap();
        }
        let stages = repository
            .query(LearningQuery::Recognition {
                as_of_ms: time(day, 23).utc_ms,
            })
            .unwrap();
        assert_eq!(stages[0]["stage"], day + 1);
        assert_eq!(stages[0]["items"], 1);
    }

    let acquired = repository
        .query(LearningQuery::Recognition {
            as_of_ms: time(20, 23).utc_ms,
        })
        .unwrap();
    assert_eq!(acquired[0]["stage"], 7);

    repository.erase().unwrap();
    for slot in 0..3 {
        let event = practice(0, slot);
        repository.record(&event.id.0, &event.encode().unwrap()).unwrap();
    }
    let expired = repository
        .query(LearningQuery::Recognition {
            as_of_ms: time(3, 23).utc_ms,
        })
        .unwrap();
    assert_eq!(expired[0]["stage"], 0);
}

#[test]
fn normalization_failure_rolls_back_parent_event_and_earlier_attempts() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();
    connection
        .execute(
            "CREATE UNIQUE INDEX test_failure ON learning_attempts(exercise_id)",
            Parameters::None,
        )
        .unwrap();

    let event = practice(0, 0);
    assert!(repository.record(&event.id.0, &event.encode().unwrap()).is_err());
    let totals = repository
        .query(LearningQuery::Overview {
            period: Default::default(),
        })
        .unwrap();
    assert_eq!(totals[0]["sessions"], 0);
    assert_eq!(totals[0]["attempts"], 0);
}

#[test]
fn history_cursor_orders_equal_timestamps_by_stable_identity() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();

    for index in 0..105 {
        let mut event = practice(0, 0);
        event.id = EventId(format!("fixture-{index:03}"));
        if let LearningEventKind::Practice { attempts } = &mut event.activity {
            for (index, attempt) in attempts.iter_mut().enumerate() {
                attempt.id = EventId(format!("{}:{index}", event.id.0));
            }
        }
        repository.record(&event.id.0, &event.encode().unwrap()).unwrap();
    }

    let page = repository
        .query(LearningQuery::History {
            period: Default::default(),
            before: None,
        })
        .unwrap();
    assert_eq!(page.len(), 100);
    assert_eq!(page[0]["session_id"], "fixture-104");

    let second = repository
        .query(LearningQuery::History {
            period: Default::default(),
            before: Some((time(0, 8).utc_ms, "fixture-005".into())),
        })
        .unwrap();
    assert_eq!(second.len(), 5);
    assert_eq!(second[0]["session_id"], "fixture-004");

    let skill = repository
        .query(LearningQuery::Skills {
            period: Default::default(),
        })
        .unwrap();
    assert_eq!(skill[0]["observations"], json!(420));

    for query in [
        LearningQuery::Activity { period: Default::default() },
        LearningQuery::Exercises { period: Default::default() },
        LearningQuery::Items { period: Default::default(), domain: None, offset: 0 },
        LearningQuery::Games { period: Default::default() },
        LearningQuery::StudySets { period: Default::default() },
        LearningQuery::RecognitionItems {
            as_of_ms: time(1, 0).utc_ms,
            domain: "hanzi".into(),
            offset: 0,
        },
    ] {
        repository.query(query).unwrap();
    }
}
