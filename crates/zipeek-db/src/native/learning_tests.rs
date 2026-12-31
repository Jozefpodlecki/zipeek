use super::learning::NativeLearningRepository;
use super::*;
use crate::learning::history_summary::HistorySummary;
use crate::learning::queries::HistoryPageSize;
use crate::learning::queries::*;
use crate::learning::retention::HistoryPruneRequest;
use crate::word_sets::*;
use serde_json::json;
use zipeek_pedagogy::learning::assessment::*;
use zipeek_pedagogy::learning::*;

fn time(day: usize, hour: i64) -> LearningTime {
    let local_date = format!("2026-11-{:02}", day + 1);
    let utc_ms =
        zipeek_pedagogy::local_day_number(&local_date).unwrap() * DAY_MS + hour * 3_600_000;
    LearningTime {
        utc_ms,
        timezone_iana: "UTC".into(),
        offset_minutes: 0,
        local_date,
    }
}

fn practice(day: usize, slot: usize) -> LearningEvent {
    let id = format!("fixture-{day}-{slot}");
    let at = time(day, 8 + slot as i64);
    let count = if slot == 0 { 4 } else { 1 };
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
        practice_session_id: None,
        id: EventId(id),
        started_at_ms: Some(at.utc_ms),
        completed_at: at,
        source: RecordingSource::Learner,
        recognition_policy: Default::default(),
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
    assert!(
        repository
            .record(&event.id.0, &conflicting.encode().unwrap())
            .is_err()
    );

    let history = repository
        .query(LearningQuery::History {
            period: ReportingPeriod::default(),
            filter: Default::default(),
            before: None,
            at_or_before: None,
            page_size: HistoryPageSize::Hundred,
        })
        .unwrap();
    assert!(history[0].get("evidence").is_none());
    let summary = HistorySummary::decode(history[0]["summary_json"].as_str().unwrap()).unwrap();
    assert_eq!(
        summary,
        crate::learning::history_summary::HistorySummary::from_event(&event)
    );
    let detail = repository
        .query(LearningQuery::Event {
            id: event.id.0.clone(),
        })
        .unwrap();
    assert_eq!(detail[0]["evidence"], evidence);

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
        for slot in 0..10 {
            let event = practice(day, slot);
            repository
                .record(&event.id.0, &event.encode().unwrap())
                .unwrap();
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
    for slot in 0..10 {
        let event = practice(0, slot);
        repository
            .record(&event.id.0, &event.encode().unwrap())
            .unwrap();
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
    assert!(
        repository
            .record(&event.id.0, &event.encode().unwrap())
            .is_err()
    );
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
        repository
            .record(&event.id.0, &event.encode().unwrap())
            .unwrap();
    }

    let page = repository
        .query(LearningQuery::History {
            period: Default::default(),
            filter: Default::default(),
            before: None,
            at_or_before: None,
            page_size: HistoryPageSize::Hundred,
        })
        .unwrap();
    assert_eq!(page.len(), 101);
    assert_eq!(page[0]["session_id"], "fixture-104");

    let second = repository
        .query(LearningQuery::History {
            period: Default::default(),
            filter: Default::default(),
            before: Some((time(0, 8).utc_ms, "fixture-005".into())),
            at_or_before: None,
            page_size: HistoryPageSize::Hundred,
        })
        .unwrap();
    assert_eq!(second.len(), 5);
    assert_eq!(second[0]["session_id"], "fixture-004");

    for (page_size, expected) in [
        (HistoryPageSize::TwentyFive, 26),
        (HistoryPageSize::Fifty, 51),
        (HistoryPageSize::Hundred, 101),
    ] {
        let page = repository
            .query(LearningQuery::History {
                period: Default::default(),
                filter: Default::default(),
                before: None,
                at_or_before: None,
                page_size,
            })
            .unwrap();
        assert_eq!(page.len(), expected);
        assert!(page.iter().all(|row| row.get("evidence").is_none()));
    }

    let anchored = repository
        .query(LearningQuery::History {
            period: Default::default(),
            filter: Default::default(),
            before: None,
            at_or_before: Some((time(0, 8).utc_ms, "fixture-090".into())),
            page_size: HistoryPageSize::TwentyFive,
        })
        .unwrap();
    assert_eq!(anchored.len(), 26);
    assert_eq!(anchored[0]["session_id"], "fixture-090");
    assert_eq!(anchored[25]["session_id"], "fixture-065");

    let skill = repository
        .query(LearningQuery::Skills {
            period: Default::default(),
        })
        .unwrap();
    assert_eq!(skill[0]["observations"], json!(420));

    for query in [
        LearningQuery::Activity {
            period: Default::default(),
        },
        LearningQuery::Exercises {
            period: Default::default(),
        },
        LearningQuery::Items {
            period: Default::default(),
            domain: None,
            offset: 0,
        },
        LearningQuery::Games {
            period: Default::default(),
        },
        LearningQuery::StudySets {
            period: Default::default(),
        },
        LearningQuery::RecognitionItems {
            as_of_ms: time(1, 0).utc_ms,
            domain: "hanzi".into(),
            offset: 0,
        },
    ] {
        repository.query(query).unwrap();
    }
}

#[test]
fn reporting_periods_attribute_attempts_to_their_own_time_across_midnight() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();
    let mut event = practice(0, 0);
    event.started_at_ms = Some(time(0, 23).utc_ms);
    event.completed_at = time(1, 1);
    let LearningEventKind::Practice { attempts } = &mut event.activity else {
        unreachable!();
    };
    attempts.truncate(3);
    attempts[0].occurred_at = time(0, 23);
    attempts[1].occurred_at = time(1, 0);
    attempts[1].outcome = ExerciseOutcome::Completed;
    attempts[2].occurred_at = time(1, 0);
    if let ExerciseOutcome::Assessed(assessment) = &mut attempts[2].outcome {
        assessment.verdict = ExerciseVerdict::Incorrect;
        assessment.mistakes = 1;
        assessment.assisted = true;
        assessment.item_evidence[0].verdict = ExerciseVerdict::Incorrect;
        assessment.item_evidence[0].mistakes = 1;
        assessment.item_evidence[0].assisted = true;
    }
    repository
        .record(&event.id.0, &event.encode().unwrap())
        .unwrap();

    let previous_day = ReportingPeriod {
        start_ms: Some(time(0, 0).utc_ms),
        end_ms: Some(time(1, 0).utc_ms - 1),
    };
    let overview = repository
        .query(LearningQuery::Overview {
            period: previous_day.clone(),
        })
        .unwrap();
    assert_eq!(overview[0]["sessions"], 0);
    assert_eq!(overview[0]["attempts"], 1);
    assert_eq!(overview[0]["assessed"], 1);
    assert_eq!(overview[0]["correct"], 1);
    assert_eq!(overview[0]["active_days"], 1);
    let activity = repository
        .query(LearningQuery::Activity {
            period: previous_day,
        })
        .unwrap();
    assert_eq!(activity.len(), 1);
    assert_eq!(activity[0]["day"], "2026-11-01");
    assert_eq!(activity[0]["events"], 0);
    assert_eq!(activity[0]["attempts"], 1);

    let next_day = ReportingPeriod {
        start_ms: Some(time(1, 0).utc_ms),
        end_ms: Some(time(2, 0).utc_ms - 1),
    };
    let overview = repository
        .query(LearningQuery::Overview { period: next_day })
        .unwrap();
    assert_eq!(overview[0]["sessions"], 1);
    assert_eq!(overview[0]["attempts"], 2);
    assert_eq!(overview[0]["assessed"], 1);
    assert_eq!(overview[0]["correct"], 0);
    let activity = repository
        .query(LearningQuery::Activity {
            period: Default::default(),
        })
        .unwrap();
    assert_eq!(activity.len(), 2);
    assert_eq!(activity[0]["attempts"], 1);
    assert_eq!(activity[1]["attempts"], 2);
    assert_eq!(activity[1]["events"], 1);
}

#[test]
fn activity_uses_recorded_local_dates_when_utc_stays_on_one_date() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();
    let local_time = |hour, date: &str| LearningTime {
        utc_ms: time(0, hour).utc_ms,
        timezone_iana: "Asia/Shanghai".to_owned(),
        offset_minutes: 480,
        local_date: date.to_owned(),
    };
    let mut event = practice(0, 0);
    event.started_at_ms = Some(time(0, 15).utc_ms);
    event.completed_at = local_time(17, "2026-11-02");
    if let LearningEventKind::Practice { attempts } = &mut event.activity {
        attempts.truncate(2);
        attempts[0].occurred_at = local_time(15, "2026-11-01");
        attempts[1].occurred_at = local_time(16, "2026-11-02");
    }
    repository
        .record(&event.id.0, &event.encode().unwrap())
        .unwrap();
    let activity = repository
        .query(LearningQuery::Activity {
            period: Default::default(),
        })
        .unwrap();
    assert_eq!(activity.len(), 2);
    assert_eq!(activity[0]["day"], "2026-11-01");
    assert_eq!(activity[0]["events"], 0);
    assert_eq!(activity[0]["attempts"], 1);
    assert_eq!(activity[1]["day"], "2026-11-02");
    assert_eq!(activity[1]["events"], 1);
    assert_eq!(activity[1]["attempts"], 1);
}

#[test]
fn empty_practice_sessions_do_not_create_recorded_activity() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();
    let mut event = practice(0, 0);
    event.activity = LearningEventKind::Practice {
        attempts: Vec::new(),
    };
    assert!(
        repository
            .record(&event.id.0, &serde_json::to_string(&event).unwrap())
            .is_err()
    );
    let overview = repository
        .query(LearningQuery::Overview {
            period: Default::default(),
        })
        .unwrap();
    assert_eq!(overview[0]["sessions"], 0);
    assert_eq!(overview[0]["active_days"], 0);
}

#[test]
fn history_filters_and_calendar_preserve_cursor_and_provenance() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();
    let learner = practice(0, 0);
    let mut simulator = practice(1, 0);
    simulator.source = RecordingSource::Simulator;
    for event in [learner, simulator] {
        repository
            .record(&event.id.0, &event.encode().unwrap())
            .unwrap();
    }
    let filter = HistoryFilter {
        category: HistoryCategory::Practice,
        origin: HistoryOrigin::Simulator,
        search: "水".into(),
        day: Some("2026-11-02".into()),
    };
    let page = repository
        .query(LearningQuery::History {
            period: Default::default(),
            filter: filter.clone(),
            before: None,
            at_or_before: None,
            page_size: HistoryPageSize::Hundred,
        })
        .unwrap();
    assert_eq!(page.len(), 1);
    assert_eq!(page[0]["session_id"], "fixture-1-0");
    assert_eq!(page[0]["source"], "simulator");
    assert_eq!(page[0]["local_day"], "2026-11-02");
    let calendar = repository
        .query(LearningQuery::HistoryCalendar {
            period: Default::default(),
            filter: HistoryFilter {
                origin: HistoryOrigin::All,
                ..filter.clone()
            },
            week: HistoryWeek {
                start: "2026-11-01".into(),
                end: "2026-11-07".into(),
            },
        })
        .unwrap();
    assert_eq!(calendar.len(), 2);
    assert_eq!(calendar[0]["practice"], json!(1));
    let literal = repository
        .query(LearningQuery::History {
            period: Default::default(),
            filter: HistoryFilter {
                search: "' OR 1=1 --".into(),
                ..filter
            },
            before: None,
            at_or_before: None,
            page_size: Default::default(),
        })
        .unwrap();
    assert!(literal.is_empty());
}

#[test]
fn incremental_rounds_share_one_recognition_session_and_replay_idempotently() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();

    let make_round = |session: &str, index: usize, slot: usize| {
        let mut event = practice(0, slot);
        event.id = EventId(format!("{session}/round/{index}"));
        event.practice_session_id = Some(EventId(session.into()));
        event.recognition_policy = zipeek_pedagogy::RecognitionPolicy {
            required_days: 1,
            interval_hours: 0,
            daily_successes: 2,
            minimum_sessions: 1,
        };
        let LearningEventKind::Practice { attempts } = &mut event.activity else {
            panic!("expected Practice fixture");
        };
        attempts.truncate(1);
        attempts[0].id = EventId(format!("{}:0", event.id.0));
        event
    };
    let first = make_round("incremental-session", 0, 1);
    let second = make_round("incremental-session", 1, 2);
    let third = make_round("another-session", 0, 3);
    for event in [&first, &second, &first] {
        repository
            .record(&event.id.0, &event.encode().unwrap())
            .unwrap();
    }
    let rows = repository
        .query(LearningQuery::Overview {
            period: ReportingPeriod::default(),
        })
        .unwrap();
    assert_eq!(rows[0]["sessions"], 1);
    assert_eq!(rows[0]["attempts"], 2);
    let pending = repository
        .query(LearningQuery::PracticeRoundEvents {
            session_id: "incremental-session".into(),
            event_ids: vec![first.id.0.clone(), second.id.0.clone()],
        })
        .unwrap();
    assert_eq!(pending.len(), 2);
    let selected = repository
        .query(LearningQuery::PracticeRoundEvents {
            session_id: "incremental-session".into(),
            event_ids: vec![second.id.0.clone()],
        })
        .unwrap();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0]["event_id"], second.id.0.as_str());
    assert_eq!(selected[0]["evidence"], second.encode().unwrap());
    assert!(
        LearningQuery::PracticeRoundEvents {
            session_id: "incremental-session".into(),
            event_ids: vec![third.id.0.clone()],
        }
        .plan()
        .is_err()
    );
    for event_ids in [
        vec![],
        vec![first.id.0.clone(); 65],
        vec!["incremental-session/round/01".into()],
    ] {
        assert!(
            LearningQuery::PracticeRoundEvents {
                session_id: "incremental-session".into(),
                event_ids,
            }
            .plan()
            .is_err()
        );
    }
    let item_rows = repository
        .query(LearningQuery::RecognitionItems {
            as_of_ms: second.completed_at.utc_ms,
            domain: "hanzi".into(),
            offset: 0,
        })
        .unwrap();
    assert_eq!(item_rows[0]["acquired"], false);
    repository
        .record(&third.id.0, &third.encode().unwrap())
        .unwrap();
    let item_rows = repository
        .query(LearningQuery::RecognitionItems {
            as_of_ms: third.completed_at.utc_ms,
            domain: "hanzi".into(),
            offset: 0,
        })
        .unwrap();
    assert_eq!(item_rows[0]["acquired"], true);
}

#[test]
fn word_set_replacement_rejects_unknown_dictionary_ids_before_mutation() {
    let environment = Environment::new().unwrap();
    let dictionary = environment.open(StorageLocation::InMemory).unwrap();
    let dictionary = dictionary.connect().unwrap();
    dictionary
        .execute(
            "CREATE TABLE lexical_entries (id INTEGER PRIMARY KEY)",
            Parameters::None,
        )
        .unwrap();
    dictionary
        .execute(
            "INSERT INTO lexical_entries VALUES (1), (12)",
            Parameters::None,
        )
        .unwrap();
    let personal = environment.open(StorageLocation::InMemory).unwrap();
    let connection = personal.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();
    let set = UserWordSet {
        id: "0123456789abcdef0123456789abcdef".parse().unwrap(),
        name: "Learner's review; SELECT 1".into(),
        word_ids: vec![1, 12],
    };
    repository
        .replace_word_sets(
            &dictionary,
            ReplaceWordSets {
                expected: None,
                replacement: Some(vec![set.clone()]),
            },
        )
        .unwrap();
    let mut invalid = set.clone();
    invalid.word_ids.push(i32::MAX);
    assert!(
        repository
            .replace_word_sets(
                &dictionary,
                ReplaceWordSets {
                    expected: Some(vec![set.clone()]),
                    replacement: Some(vec![invalid]),
                }
            )
            .is_err()
    );
    assert_eq!(repository.word_sets().unwrap(), Some(vec![set]));
}

#[test]
fn material_assessments_use_latest_assessment_without_promoting_unassessed_completion() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();
    let mut failed = practice(0, 1);
    let LearningEventKind::Practice { attempts } = &mut failed.activity else {
        unreachable!()
    };
    let ExerciseOutcome::Assessed(assessment) = &mut attempts[0].outcome else {
        unreachable!()
    };
    assessment.verdict = ExerciseVerdict::Incorrect;
    assessment.mistakes = 1;
    assessment.item_evidence[0].verdict = ExerciseVerdict::Incorrect;
    assessment.item_evidence[0].mistakes = 1;
    repository
        .record(&failed.id.0, &failed.encode().unwrap())
        .unwrap();
    let mut unassessed = practice(1, 1);
    let LearningEventKind::Practice { attempts } = &mut unassessed.activity else {
        unreachable!()
    };
    attempts[0].outcome = ExerciseOutcome::Completed;
    repository
        .record(&unassessed.id.0, &unassessed.encode().unwrap())
        .unwrap();
    let query = LearningQuery::MaterialAssessments {
        items: vec![LearningItem::Hanzi('\u{6c34}')],
        capability: "hanzi_recognition".into(),
    };
    let rows = repository.query(query.clone()).unwrap();
    assert_eq!(rows.len(), 1);
    let evidence: AssessmentEvidence =
        serde_json::from_str(rows[0]["details_json"].as_str().unwrap()).unwrap();
    assert_eq!(evidence.verdict, ExerciseVerdict::Incorrect);
    let clean = practice(2, 1);
    repository
        .record(&clean.id.0, &clean.encode().unwrap())
        .unwrap();
    let rows = repository.query(query).unwrap();
    assert_eq!(rows.len(), 1);
    let evidence: AssessmentEvidence =
        serde_json::from_str(rows[0]["details_json"].as_str().unwrap()).unwrap();
    assert_eq!(evidence.verdict, ExerciseVerdict::Correct);
}

fn vocabulary_mistake(day: usize, slot: usize, word: i32, exercise: &str) -> LearningEvent {
    let mut event = practice(day, slot);
    event.id = EventId(format!("search-mistake-{day}-{slot}-{word}-{exercise}"));
    let LearningEventKind::Practice { attempts } = &mut event.activity else {
        unreachable!()
    };
    attempts.truncate(1);
    attempts[0].id = EventId(format!("{}:0", event.id.0));
    attempts[0].exercise_id = exercise.to_owned();
    attempts[0].outcome = ExerciseOutcome::Assessed(ExerciseAssessment {
        verdict: ExerciseVerdict::PartiallyCorrect,
        attempts: 2,
        mistakes: 1,
        hints: 0,
        assisted: false,
        item_evidence: vec![AssessmentEvidence {
            capability: AssessmentCapability::VocabularyMeaningMatching,
            target: format!("Word {word}"),
            item: Some(LearningItem::Vocabulary(word)),
            recognition_validated: false,
            verdict: ExerciseVerdict::PartiallyCorrect,
            attempts: 2,
            mistakes: 1,
            hints: 0,
            assisted: false,
        }],
    });
    event
}

#[test]
fn mistake_vocabulary_reads_committed_word_evidence_and_filters_source_exercise_and_time() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();
    let first = vocabulary_mistake(0, 1, 7, "matching");
    let duplicate_word = vocabulary_mistake(1, 1, 7, "matching");
    let typed = vocabulary_mistake(2, 1, 9, "type");
    let mut simulator = vocabulary_mistake(2, 1, 10, "matching");
    simulator.source = RecordingSource::Simulator;
    let old = vocabulary_mistake(0, 2, 11, "matching");
    for event in [&first, &duplicate_word, &typed, &simulator, &old] {
        repository
            .record(&event.id.0, &event.encode().unwrap())
            .unwrap();
    }
    let rows = repository
        .query(LearningQuery::MistakeVocabulary {
            newest_first: true,
            exercise: Some("matching".into()),
            start_ms: time(1, 0).utc_ms,
            end_ms: time(3, 0).utc_ms,
            after: None,
        })
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["word_id"], "7");
    let rows = repository
        .query(LearningQuery::MistakeVocabulary {
            newest_first: true,
            exercise: None,
            start_ms: time(1, 0).utc_ms,
            end_ms: time(3, 0).utc_ms,
            after: None,
        })
        .unwrap();
    assert_eq!(
        rows.iter()
            .map(|row| row["word_id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["9", "7"]
    );
}

#[test]
fn mistake_vocabulary_uses_stable_bounded_keyset_pages_without_duplicate_words() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();
    for word in 1..=105 {
        let event = vocabulary_mistake((word % 3) as usize, 1, word, "matching");
        repository
            .record(&event.id.0, &event.encode().unwrap())
            .unwrap();
    }
    for newest_first in [true, false] {
        let first = repository
            .query(LearningQuery::MistakeVocabulary {
                newest_first,
                exercise: Some("matching".into()),
                start_ms: time(0, 0).utc_ms,
                end_ms: time(4, 0).utc_ms,
                after: None,
            })
            .unwrap();
        assert_eq!(first.len(), MISTAKE_VOCABULARY_PAGE_SIZE + 1);
        assert!(first.windows(2).all(|pair| {
            let a = pair[0]["last_mistake_ms"]
                .as_str()
                .unwrap()
                .parse::<i64>()
                .unwrap();
            let b = pair[1]["last_mistake_ms"]
                .as_str()
                .unwrap()
                .parse::<i64>()
                .unwrap();
            if a == b {
                pair[0]["word_id"].as_str() < pair[1]["word_id"].as_str()
            } else if newest_first {
                a > b
            } else {
                a < b
            }
        }));
        let last = &first[MISTAKE_VOCABULARY_PAGE_SIZE - 1];
        let cursor = (
            last["last_mistake_ms"].as_str().unwrap().parse().unwrap(),
            last["word_id"].as_str().unwrap().to_owned(),
        );
        let second = repository
            .query(LearningQuery::MistakeVocabulary {
                newest_first,
                exercise: Some("matching".into()),
                start_ms: time(0, 0).utc_ms,
                end_ms: time(4, 0).utc_ms,
                after: Some(cursor),
            })
            .unwrap();
        assert_eq!(second.len(), 5);
        assert!(second.iter().all(|row| {
            !first[..MISTAKE_VOCABULARY_PAGE_SIZE]
                .iter()
                .any(|old| old["word_id"] == row["word_id"])
        }));
    }
}

#[test]
fn history_retention_is_bounded_ordered_and_reprojects_atomically() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();
    for day in 0..7 {
        let event = practice(day, 0);
        repository
            .record(&event.id.0, &event.encode().unwrap())
            .unwrap();
    }
    let mut simulator = practice(0, 1);
    simulator.source = RecordingSource::Simulator;
    repository
        .record(&simulator.id.0, &simulator.encode().unwrap())
        .unwrap();
    let request = HistoryPruneRequest {
        now_ms: time(6, 9).utc_ms,
        minimum_age_ms: DAY_MS,
        interval_ms: 300_000,
        batch_size: 2,
    };
    assert_eq!(repository.prune_history(request).unwrap(), 2);
    let ids = repository
        .query(LearningQuery::Evidence { before: None })
        .unwrap();
    assert!(
        !ids.iter()
            .any(|row| row["session_id"] == "fixture-0-0" || row["session_id"] == "fixture-1-0")
    );
    assert!(ids.iter().any(|row| row["session_id"] == "fixture-0-1"));
    assert_eq!(repository.prune_history(request).unwrap(), 0);
    let request = HistoryPruneRequest {
        now_ms: request.now_ms + 300_000,
        batch_size: 100,
        ..request
    };
    assert_eq!(repository.prune_history(request).unwrap(), 4);
    let overview = repository
        .query(LearningQuery::Overview {
            period: Default::default(),
        })
        .unwrap();
    assert_eq!(overview[0]["sessions"], 2);
    assert_eq!(overview[0]["attempts"], 5);
    let recognition = repository
        .query(LearningQuery::RecognitionItems {
            as_of_ms: request.now_ms,
            domain: "hanzi".into(),
            offset: 0,
        })
        .unwrap();
    assert_eq!(recognition.len(), 1);
    assert_eq!(recognition[0]["acquired"], false);
    let invalid = HistoryPruneRequest {
        batch_size: 0,
        now_ms: request.now_ms + 300_000,
        ..request
    };
    assert!(repository.prune_history(invalid).is_err());
    assert_eq!(
        repository
            .prune_history(HistoryPruneRequest {
                now_ms: invalid.now_ms,
                minimum_age_ms: 300_000,
                ..request
            })
            .unwrap(),
        1
    );
    let overview = repository
        .query(LearningQuery::Overview {
            period: Default::default(),
        })
        .unwrap();
    assert_eq!(overview[0]["sessions"], 1);
    assert_eq!(overview[0]["attempts"], 1);
}

#[test]
fn history_retention_rolls_back_deletions_and_schedule_on_invalid_evidence() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeLearningRepository::new(&connection);
    repository.initialize().unwrap();
    let first = practice(0, 0);
    let second = practice(1, 0);
    for event in [&first, &second] {
        repository
            .record(&event.id.0, &event.encode().unwrap())
            .unwrap();
    }
    connection
        .execute(
            "UPDATE learning_events SET evidence_json = '{}' WHERE event_id = 'fixture-1-0'",
            Parameters::None,
        )
        .unwrap();
    let request = HistoryPruneRequest {
        now_ms: time(3, 8).utc_ms,
        minimum_age_ms: DAY_MS,
        interval_ms: 300_000,
        batch_size: 5,
    };
    assert!(repository.prune_history(request).is_err());
    assert_eq!(
        repository
            .query(LearningQuery::Event {
                id: first.id.0.clone()
            })
            .unwrap()
            .len(),
        1
    );
    connection
        .execute(
            "UPDATE learning_events SET evidence_json = ? WHERE event_id = ?",
            Parameters::Positional(&[&second.encode().unwrap(), &second.id.0]),
        )
        .unwrap();
    assert_eq!(repository.prune_history(request).unwrap(), 2);
}
