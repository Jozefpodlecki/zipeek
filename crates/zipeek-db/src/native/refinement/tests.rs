use super::{claim, claim_matches, execute, handle, initialize, mutation, one, prepare, queries};
use crate::dictionary;
use crate::native::{Connection, GeneratorDatabase, Parameters};
use crate::refinement::{Attribution, Claim, HistoryRequest, HistoryView, JobOutcome, LexicalChangeSet, RawKey, RefinementError, RefinementHistory, RefinementRequest, SOURCE_MUTATION_BLOCKED_REASON};

fn fixture() -> GeneratorDatabase {
    let database = GeneratorDatabase::open().unwrap();
    let connection = database.connection();
    for statement in dictionary::SCHEMA_SQL
        .split(';')
        .map(str::trim)
        .filter(|statement| !statement.is_empty())
    {
        connection.execute(statement, Parameters::None).unwrap();
    }
    for statement in [
        "INSERT INTO lexical_entries (id,simplified,traditional,pinyin,pinyin_numeric,kind,review_status,hanzi_count,character_count) VALUES (1,'字','字','zì','zi4','word','pending',1,1)",
        "INSERT INTO lexical_metadata VALUES (2,4,repeat('a',64),repeat('b',64),1,1,0,repeat('c',64))",
        "INSERT INTO lexical_senses (id,entry_id,sense_order) VALUES (1,1,1)",
        "INSERT INTO lexical_glosses VALUES (1,1,'character')",
        "INSERT INTO word_search_documents VALUES (1,'character')",
        "INSERT INTO lexical_source_snapshots VALUES (1,'cc_cedict','fixture.u8',repeat('d',64),'fixture','fixture',NULL,1,'approved')",
        "INSERT INTO lexical_raw_records VALUES (1,1,30,'字 字 [[zi4]] /character/',repeat('e',64))",
        "INSERT INTO lexical_source_references VALUES (1,NULL,NULL,1,1,1,NULL)",
    ] {
        connection.execute(statement, Parameters::None).unwrap();
    }
    initialize(connection).unwrap();
    database
}

fn changes(connection: &Connection) -> LexicalChangeSet {
    let mut senses = queries::senses(connection, 1).unwrap();
    senses[0].glosses = vec!["written character".into()];
    LexicalChangeSet {
        entry_id: 1,
        expected_revision: 0,
        kind: None,
        expression_subtype: None,
        senses,
        evidence: vec![RawKey {
            snapshot_id: 1,
            record_id: 1,
        }],
        rationale: "Fixture correction supported by supplied source".into(),
    }
}

fn attribution() -> Attribution {
    Attribution {
        provider: "mock".into(),
        model: "fixture".into(),
        reasoning: None,
        contract: "lexical-1".into(),
        supplementary: vec![],
    }
}

#[test]
fn claimed_job_commits_atomically_and_rejects_duplicate_processing() {
    let database = fixture();
    let connection = database.connection();
    let claim: Claim = serde_json::from_value(claim(connection, 3).unwrap()).unwrap();
    assert!(super::claim(connection, 3).unwrap().is_null());
    let patch = changes(connection);
    let raw_before = one(
        connection,
        "SELECT raw_content,content_sha256 FROM lexical_raw_records",
        &[],
    )
    .unwrap();
    mutation::commit(connection, &claim, patch.clone(), attribution(), 40).unwrap();
    assert!(matches!(
        mutation::commit(connection, &claim, patch, attribution(), 40),
        Err(RefinementError::Conflict)
    ));
    assert_eq!(
        queries::senses(connection, 1).unwrap()[0].glosses,
        ["written character"]
    );
    assert_eq!(
        one(
            connection,
            "SELECT raw_content,content_sha256 FROM lexical_raw_records",
            &[]
        )
        .unwrap(),
        raw_before
    );
    assert_eq!(
        one(
            connection,
            "SELECT english_text FROM word_search_documents WHERE word_id = 1",
            &[]
        )
        .unwrap()["english_text"],
        "written character"
    );
    assert_eq!(
        one(
            connection,
            "SELECT count(*) AS count FROM lexical_refinement_changes",
            &[]
        )
        .unwrap()["count"],
        1
    );
    mutation::revert(connection, 1).unwrap();
    assert_eq!(
        queries::senses(connection, 1).unwrap()[0].glosses,
        ["character"]
    );
    assert!(mutation::revert(connection, 1).is_err());
}

#[test]
fn invalid_taxonomy_rolls_back_glosses_revisions_and_audit() {
    let database = fixture();
    let connection = database.connection();
    let claim: Claim = serde_json::from_value(claim(connection, 3).unwrap()).unwrap();
    let mut patch = changes(connection);
    patch.senses[0].category_ids.push(9999);
    assert!(mutation::commit(connection, &claim, patch, attribution(), 40).is_err());
    assert_eq!(
        queries::senses(connection, 1).unwrap()[0].glosses,
        ["character"]
    );
    assert_eq!(
        one(
            connection,
            "SELECT revision FROM lexical_revisions WHERE entry_id = 1",
            &[]
        )
        .unwrap()["revision"],
        0
    );
    assert_eq!(
        one(
            connection,
            "SELECT count(*) AS count FROM lexical_refinement_changes",
            &[]
        )
        .unwrap()["count"],
        0
    );
}

#[test]
fn unrelated_senses_and_reviewed_entries_are_protected() {
    let database = fixture();
    let connection = database.connection();
    let claim: Claim = serde_json::from_value(claim(connection, 3).unwrap()).unwrap();
    let mut patch = changes(connection);
    patch.senses[0].id = Some(999);
    assert!(mutation::commit(connection, &claim, patch, attribution(), 1).is_err());
    execute(
        connection,
        "UPDATE lexical_entries SET review_status = 'reviewed' WHERE id = 1",
        &[],
    )
    .unwrap();
    assert!(matches!(
        mutation::commit(connection, &claim, changes(connection), attribution(), 1),
        Err(RefinementError::Protected)
    ));
}

#[test]
fn restart_recovers_claims_and_retains_completed_work() {
    let database = fixture();
    let connection = database.connection();
    let first: Claim = serde_json::from_value(claim(connection, 3).unwrap()).unwrap();
    initialize(connection).unwrap();
    let second: Claim = serde_json::from_value(claim(connection, 3).unwrap()).unwrap();
    assert_eq!(second.attempt, first.attempt + 1);
    assert!(claim_matches(connection, &first).is_err());
    mutation::commit(connection, &second, changes(connection), attribution(), 20).unwrap();
    initialize(connection).unwrap();
    assert!(claim(connection, 3).unwrap().is_null());
    assert_eq!(
        queries::senses(connection, 1).unwrap()[0].glosses,
        ["written character"]
    );
}

#[test]
fn manual_enqueue_is_priority_and_prepare_does_not_recover_running_claims() {
    let database = fixture();
    let connection = database.connection();
    let first: Claim = serde_json::from_value(claim(connection, 3).unwrap()).unwrap();
    handle(connection, RefinementRequest::Prepare).unwrap();
    handle(
        connection,
        RefinementRequest::Enqueue {
            entry_id: 1,
            priority: 100,
        },
    )
    .unwrap();
    claim_matches(connection, &first).unwrap();
    let row = one(
        connection,
        "SELECT priority FROM lexical_refinement_jobs WHERE target = 'entry:1'",
        &[],
    )
    .unwrap();
    assert_eq!(row["priority"], 100);
}

#[test]
fn cooperative_stop_returns_claim_to_queue_and_preserves_attempt_history() {
    let database = fixture();
    let connection = database.connection();
    let first: Claim = serde_json::from_value(claim(connection, 3).unwrap()).unwrap();
    handle(
        connection,
        RefinementRequest::Finish {
            claim: first.clone(),
            state: JobOutcome::Interrupted,
            error: Some("stop".into()),
            retry_after_ms: 0,
            latency_ms: 20,
        },
    )
    .unwrap();
    assert_eq!(one(connection, "SELECT state FROM lexical_refinement_attempts WHERE target = 'entry:1' AND attempt = 1", &[]).unwrap()["state"], "interrupted");
    let second: Claim = serde_json::from_value(claim(connection, 3).unwrap()).unwrap();
    assert_eq!(first.target, second.target);
    assert_eq!(first.attempt + 1, second.attempt);
    assert!(claim_matches(connection, &first).is_err());
}

#[test]
fn history_accepts_headword_and_decodes_typed_change_contract() {
    let database = fixture();
    let connection = database.connection();
    let first: Claim = serde_json::from_value(claim(connection, 3).unwrap()).unwrap();
    handle(
        connection,
        RefinementRequest::Event {
            claim: first.clone(),
            stage: "reasoning".into(),
            payload: "fixture".into(),
        },
    )
    .unwrap();
    mutation::commit(connection, &first, changes(connection), attribution(), 20).unwrap();
    let history: RefinementHistory = serde_json::from_value(
        handle(
            connection,
            RefinementRequest::History {
                request: HistoryRequest {
                    view: HistoryView::Attempted,
                    target: None,
                    query: "字".into(),
                    state: None,
                    limit: 20,
                    offset: 0,
                },
            },
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(history.jobs.len(), 1);
    assert!(!history.has_more);
    assert!(history.attempts.is_empty());
    assert!(history.changes.is_empty());
    assert!(history.events.is_empty());
    let details: RefinementHistory = serde_json::from_value(
        handle(
            connection,
            RefinementRequest::History {
                request: HistoryRequest {
                    view: HistoryView::Attempted,
                    target: Some(history.jobs[0].target.clone()),
                    query: String::new(),
                    state: None,
                    limit: 1,
                    offset: 0,
                },
            },
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(details.jobs.len(), 1);
    assert_eq!(details.attempts.len(), 1);
    assert_eq!(details.changes.len(), 1);
    assert_eq!(details.changes[0].changes.entry_id, 1);
    assert!(
        details
            .events
            .iter()
            .any(|event| event.stage == "reasoning")
    );
    let next: RefinementHistory = serde_json::from_value(
        handle(
            connection,
            RefinementRequest::History {
                request: HistoryRequest {
                    view: HistoryView::Attempted,
                    target: None,
                    query: "字".into(),
                    state: None,
                    limit: 1,
                    offset: 1,
                },
            },
        )
        .unwrap(),
    )
    .unwrap();
    assert!(next.jobs.is_empty());
    assert!(next.attempts.is_empty());
    assert!(next.changes.is_empty());
    assert!(next.events.is_empty());
}

#[test]
fn unresolved_sources_are_blocked_without_claims_and_old_deferrals_keep_history() {
    let database = fixture();
    let connection = database.connection();
    execute(
        connection,
        "INSERT INTO lexical_source_resolutions (snapshot_id,record_id,status) VALUES (1,1,'unresolved')",
        &[],
    )
    .unwrap();
    prepare(connection).unwrap();
    let source = || {
        one(connection, "SELECT state,attempts,error FROM lexical_refinement_jobs WHERE target = 'source:1:1'", &[]).unwrap()
    };
    assert_eq!(source()["state"], "blocked");
    assert_eq!(source()["attempts"], 0);
    assert_eq!(source()["error"], SOURCE_MUTATION_BLOCKED_REASON);
    execute(connection, "UPDATE lexical_refinement_jobs SET state = 'deferred', priority = 20, attempts = 1, error = 'old deferral' WHERE target = 'source:1:1'", &[]).unwrap();
    execute(connection, "INSERT INTO lexical_refinement_attempts (target,attempt,state,error,finished_at) VALUES ('source:1:1',1,'deferred','old deferral',current_timestamp)", &[]).unwrap();
    initialize(connection).unwrap();
    assert_eq!(source()["state"], "blocked");
    assert_eq!(source()["attempts"], 1);
    assert_eq!(one(connection, "SELECT state,error FROM lexical_refinement_attempts WHERE target = 'source:1:1'", &[]).unwrap()["error"], "old deferral");
    handle(connection, RefinementRequest::Retry { target: None }).unwrap();
    assert_eq!(source()["state"], "blocked");
    let next: Claim = serde_json::from_value(claim(connection, 3).unwrap()).unwrap();
    assert_eq!(next.entry_id, Some(1));
    assert!(claim(connection, 3).unwrap().is_null());
    let history: RefinementHistory = serde_json::from_value(queries::history(connection, HistoryRequest {
        view: HistoryView::Queue,
        target: None,
        query: String::new(),
        state: Some("blocked".into()),
        limit: 10,
        offset: 0,
    }).unwrap()).unwrap();
    assert_eq!(history.jobs.len(), 1);
    assert_eq!(history.jobs[0].target, "source:1:1");
}

#[test]
fn recorded_event_history_filters_and_paginates_by_persistent_id() {
    let database = fixture();
    let connection = database.connection();
    let job: Claim = serde_json::from_value(claim(connection, 3).unwrap()).unwrap();
    for (stage, payload) in [("category_prefetch", "first"), ("search_lexical_categories", "second"), ("category_prefetch", "third")] {
        handle(connection, RefinementRequest::Event { claim: job.clone(), stage: stage.into(), payload: payload.into() }).unwrap();
    }
    let mut request = HistoryRequest { view: HistoryView::Events, target: None, query: "字".into(), state: Some("category_prefetch".into()), limit: 1, offset: 0 };
    let first: RefinementHistory = serde_json::from_value(queries::history(connection, request.clone()).unwrap()).unwrap();
    assert!(first.has_more);
    assert_eq!(first.events.len(), 1);
    assert_eq!(first.events[0].payload, "third");
    assert_eq!(first.events[0].headword.as_deref(), Some("字"));
    assert!(first.events[0].timestamp_ms > 0);
    request.target = Some(job.target.clone());
    request.offset = 1;
    let second: RefinementHistory = serde_json::from_value(queries::history(connection, request.clone()).unwrap()).unwrap();
    assert!(!second.has_more);
    assert_eq!(second.events.len(), 1);
    assert_eq!(second.events[0].payload, "first");
    assert!(second.events[0].id < first.events[0].id);
    request.target = Some("entry:999999".into());
    let missing: RefinementHistory = serde_json::from_value(queries::history(connection, request).unwrap()).unwrap();
    assert!(missing.events.is_empty());
}
