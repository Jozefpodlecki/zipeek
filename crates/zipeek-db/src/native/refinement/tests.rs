use super::{NativeRefinementError, RefinementRepository};
use crate::dictionary;
use crate::native::QueryParameters;
use crate::native::{Connection, GeneratorDatabase, Parameters};
use crate::refinement::{
    Attribution, Claim, HistoryRequest, HistoryView, JobOutcome, LexicalChangeSet, RawKey,
    RefinementError, RefinementHistory, RefinementRequest, SOURCE_MUTATION_BLOCKED_REASON,
};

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
        "INSERT INTO word_summaries VALUES (1,'character','character',NULL)",
        "INSERT INTO word_english_glosses VALUES (1,'character')",
        "INSERT INTO lexical_source_snapshots VALUES (1,'cc_cedict','fixture.u8',repeat('d',64),'fixture','fixture',NULL,1,'approved')",
        "INSERT INTO lexical_raw_records VALUES (1,1,30,'字 字 [[zi4]] /character/',repeat('e',64))",
        "INSERT INTO lexical_source_references VALUES (1,NULL,NULL,1,1,1,NULL)",
    ] {
        connection.execute(statement, Parameters::None).unwrap();
    }
    RefinementRepository::new(connection).initialize().unwrap();
    database
}

#[test]
fn selected_claim_never_falls_back_to_another_pending_entry() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    let missing = repository
        .handle(RefinementRequest::ClaimEntry {
            max_attempts: 3,
            entry_id: 2,
        })
        .unwrap();
    assert!(missing.is_null());
    let selected: Claim = serde_json::from_value(
        repository
            .handle(RefinementRequest::ClaimEntry {
                max_attempts: 3,
                entry_id: 1,
            })
            .unwrap(),
    )
    .unwrap();
    assert_eq!(selected.entry_id, Some(1));
    assert!(
        repository
            .handle(RefinementRequest::ClaimEntry {
                max_attempts: 3,
                entry_id: 1
            })
            .unwrap()
            .is_null()
    );
    assert!(repository.claim(3).unwrap().is_null());
}

#[test]
fn selected_claim_does_not_exhaust_unrelated_jobs() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    repository.execute("UPDATE lexical_refinement_jobs SET attempts = 3 WHERE entry_id = 1", QueryParameters::EMPTY).unwrap();
    assert!(repository.handle(RefinementRequest::ClaimEntry { max_attempts: 3, entry_id: 2 }).unwrap().is_null());
    assert_eq!(repository.one("SELECT state FROM lexical_refinement_jobs WHERE entry_id = 1", QueryParameters::EMPTY).unwrap()["state"], "pending");
    assert!(repository.claim(3).unwrap().is_null());
    assert_eq!(repository.one("SELECT state FROM lexical_refinement_jobs WHERE entry_id = 1", QueryParameters::EMPTY).unwrap()["state"], "failed");
}

fn changes(connection: &Connection) -> LexicalChangeSet {
    let mut senses = RefinementRepository::new(connection).senses(1).unwrap();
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
    let repository = RefinementRepository::new(connection);
    let claim: Claim = serde_json::from_value(repository.claim(3).unwrap()).unwrap();
    assert!(repository.claim(3).unwrap().is_null());
    let patch = changes(connection);
    let raw_before = repository
        .one(
            "SELECT raw_content,content_sha256 FROM lexical_raw_records",
            QueryParameters::EMPTY,
        )
        .unwrap();
    repository
        .commit(&claim, patch.clone(), attribution(), 40)
        .unwrap();
    assert!(matches!(
        repository.commit(&claim, patch, attribution(), 40),
        Err(NativeRefinementError::Conflict)
    ));
    assert_eq!(
        repository.senses(1).unwrap()[0].glosses,
        ["written character"]
    );
    assert_eq!(
        repository
            .one(
                "SELECT raw_content,content_sha256 FROM lexical_raw_records",
                QueryParameters::EMPTY
            )
            .unwrap(),
        raw_before
    );
    assert_eq!(
        repository
            .one(
                "SELECT english_text FROM word_search_documents WHERE word_id = 1",
                QueryParameters::EMPTY
            )
            .unwrap()["english_text"],
        "written character"
    );
    assert_eq!(
        repository
            .one(
                "SELECT count(*) AS count FROM lexical_refinement_changes",
                QueryParameters::EMPTY
            )
            .unwrap()["count"],
        1
    );
    assert_eq!(
        repository
            .one(
                "SELECT english, first_english FROM word_summaries WHERE word_id = 1",
                QueryParameters::EMPTY
            )
            .unwrap()["english"],
        "written character"
    );
    assert_eq!(
        repository
            .one(
                "SELECT normalized_gloss FROM word_english_glosses WHERE word_id = 1",
                QueryParameters::EMPTY
            )
            .unwrap()["normalized_gloss"],
        "written character"
    );
    repository.revert(1).unwrap();
    assert_eq!(
        repository
            .one(
                "SELECT english FROM word_summaries WHERE word_id = 1",
                QueryParameters::EMPTY
            )
            .unwrap()["english"],
        "character"
    );
    assert_eq!(
        repository
            .one(
                "SELECT normalized_gloss FROM word_english_glosses WHERE word_id = 1",
                QueryParameters::EMPTY
            )
            .unwrap()["normalized_gloss"],
        "character"
    );
    assert_eq!(repository.senses(1).unwrap()[0].glosses, ["character"]);
    assert!(repository.revert(1).is_err());
}

#[test]
fn invalid_taxonomy_rolls_back_glosses_revisions_and_audit() {
    let database = fixture();
    let connection = database.connection();
    let repository = RefinementRepository::new(connection);
    let claim: Claim = serde_json::from_value(repository.claim(3).unwrap()).unwrap();
    let mut patch = changes(connection);
    patch.senses[0].category_ids.push(9999);
    assert!(repository.commit(&claim, patch, attribution(), 40).is_err());
    assert_eq!(repository.senses(1).unwrap()[0].glosses, ["character"]);
    assert_eq!(
        repository
            .one(
                "SELECT revision FROM lexical_revisions WHERE entry_id = 1",
                QueryParameters::EMPTY
            )
            .unwrap()["revision"],
        0
    );
    assert_eq!(
        repository
            .one(
                "SELECT count(*) AS count FROM lexical_refinement_changes",
                QueryParameters::EMPTY
            )
            .unwrap()["count"],
        0
    );
}

#[test]
fn unrelated_senses_and_reviewed_entries_are_protected() {
    let database = fixture();
    let connection = database.connection();
    let repository = RefinementRepository::new(connection);
    let claim: Claim = serde_json::from_value(repository.claim(3).unwrap()).unwrap();
    let mut patch = changes(connection);
    patch.senses[0].id = Some(999);
    assert!(repository.commit(&claim, patch, attribution(), 1).is_err());
    repository
        .execute(
            "UPDATE lexical_entries SET review_status = 'reviewed' WHERE id = 1",
            QueryParameters::EMPTY,
        )
        .unwrap();
    assert!(matches!(
        repository.commit(&claim, changes(connection), attribution(), 1),
        Err(NativeRefinementError::Protected)
    ));
}

#[test]
fn restart_recovers_claims_and_retains_completed_work() {
    let database = fixture();
    let connection = database.connection();
    let repository = RefinementRepository::new(connection);
    let first: Claim = serde_json::from_value(repository.claim(3).unwrap()).unwrap();
    repository.initialize().unwrap();
    let second: Claim = serde_json::from_value(repository.claim(3).unwrap()).unwrap();
    assert_eq!(second.attempt, first.attempt + 1);
    assert!(repository.claim_matches(&first).is_err());
    repository
        .commit(&second, changes(connection), attribution(), 20)
        .unwrap();
    repository.initialize().unwrap();
    assert!(repository.claim(3).unwrap().is_null());
    assert_eq!(
        repository.senses(1).unwrap()[0].glosses,
        ["written character"]
    );
}

#[test]
fn manual_enqueue_is_priority_and_prepare_does_not_recover_running_claims() {
    let database = fixture();
    let connection = database.connection();
    let repository = RefinementRepository::new(connection);
    let first: Claim = serde_json::from_value(repository.claim(3).unwrap()).unwrap();
    repository.handle(RefinementRequest::Prepare).unwrap();
    repository
        .handle(RefinementRequest::Enqueue {
            entry_id: 1,
            priority: 100,
        })
        .unwrap();
    repository.claim_matches(&first).unwrap();
    let row = repository
        .one(
            "SELECT priority FROM lexical_refinement_jobs WHERE target = 'entry:1'",
            QueryParameters::EMPTY,
        )
        .unwrap();
    assert_eq!(row["priority"], 100);
}

#[test]
fn cooperative_stop_returns_claim_to_queue_and_preserves_attempt_history() {
    let database = fixture();
    let connection = database.connection();
    let repository = RefinementRepository::new(connection);
    let first: Claim = serde_json::from_value(repository.claim(3).unwrap()).unwrap();
    repository
        .handle(RefinementRequest::Finish {
            claim: first.clone(),
            state: JobOutcome::Interrupted,
            error: Some("stop".into()),
            retry_after_ms: 0,
            latency_ms: 20,
        })
        .unwrap();
    assert_eq!(repository.one("SELECT state FROM lexical_refinement_attempts WHERE target = 'entry:1' AND attempt = 1", QueryParameters::EMPTY).unwrap()["state"], "interrupted");
    let second: Claim = serde_json::from_value(repository.claim(3).unwrap()).unwrap();
    assert_eq!(first.target, second.target);
    assert_eq!(first.attempt + 1, second.attempt);
    assert!(repository.claim_matches(&first).is_err());
}

#[test]
fn history_accepts_headword_and_decodes_typed_change_contract() {
    let database = fixture();
    let connection = database.connection();
    let repository = RefinementRepository::new(connection);
    let first: Claim = serde_json::from_value(repository.claim(3).unwrap()).unwrap();
    repository
        .handle(RefinementRequest::Event {
            claim: first.clone(),
            stage: "reasoning".into(),
            payload: "fixture".into(),
        })
        .unwrap();
    repository
        .commit(&first, changes(connection), attribution(), 20)
        .unwrap();
    let history: RefinementHistory = serde_json::from_value(
        repository
            .handle(RefinementRequest::History {
                request: HistoryRequest {
                    view: HistoryView::Attempted,
                    target: None,
                    query: "字".into(),
                    state: None,
                    limit: 20,
                    offset: 0,
                },
            })
            .unwrap(),
    )
    .unwrap();
    assert_eq!(history.jobs.len(), 1);
    assert!(!history.has_more);
    assert!(history.attempts.is_empty());
    assert!(history.changes.is_empty());
    assert!(history.events.is_empty());
    let details: RefinementHistory = serde_json::from_value(
        repository
            .handle(RefinementRequest::History {
                request: HistoryRequest {
                    view: HistoryView::Attempted,
                    target: Some(history.jobs[0].target.clone()),
                    query: String::new(),
                    state: None,
                    limit: 1,
                    offset: 0,
                },
            })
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
        repository
            .handle(RefinementRequest::History {
                request: HistoryRequest {
                    view: HistoryView::Attempted,
                    target: None,
                    query: "字".into(),
                    state: None,
                    limit: 1,
                    offset: 1,
                },
            })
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
    let repository = RefinementRepository::new(connection);
    repository.execute("INSERT INTO lexical_source_resolutions (snapshot_id,record_id,status) VALUES (1,1,'unresolved')",
        QueryParameters::EMPTY,
    )
    .unwrap();
    repository.prepare().unwrap();
    let source = || {
        repository.one("SELECT state,attempts,error FROM lexical_refinement_jobs WHERE target = 'source:1:1'", QueryParameters::EMPTY).unwrap()
    };
    assert_eq!(source()["state"], "blocked");
    assert_eq!(source()["attempts"], 0);
    assert_eq!(source()["error"], SOURCE_MUTATION_BLOCKED_REASON);
    repository.execute("UPDATE lexical_refinement_jobs SET state = 'deferred', priority = 20, attempts = 1, error = 'old deferral' WHERE target = 'source:1:1'", QueryParameters::EMPTY).unwrap();
    repository.execute("INSERT INTO lexical_refinement_attempts (target,attempt,state,error,finished_at) VALUES ('source:1:1',1,'deferred','old deferral',current_timestamp)", QueryParameters::EMPTY).unwrap();
    repository.initialize().unwrap();
    assert_eq!(source()["state"], "blocked");
    assert_eq!(source()["attempts"], 1);
    assert_eq!(
        repository
            .one(
                "SELECT state,error FROM lexical_refinement_attempts WHERE target = 'source:1:1'",
                QueryParameters::EMPTY
            )
            .unwrap()["error"],
        "old deferral"
    );
    repository
        .handle(RefinementRequest::Retry { target: None })
        .unwrap();
    assert_eq!(source()["state"], "blocked");
    let next: Claim = serde_json::from_value(repository.claim(3).unwrap()).unwrap();
    assert_eq!(next.entry_id, Some(1));
    assert!(repository.claim(3).unwrap().is_null());
    let history: RefinementHistory = serde_json::from_value(
        repository
            .history(HistoryRequest {
                view: HistoryView::Queue,
                target: None,
                query: String::new(),
                state: Some("blocked".into()),
                limit: 10,
                offset: 0,
            })
            .unwrap(),
    )
    .unwrap();
    assert_eq!(history.jobs.len(), 1);
    assert_eq!(history.jobs[0].target, "source:1:1");
}

#[test]
fn recorded_event_history_filters_and_paginates_by_persistent_id() {
    let database = fixture();
    let connection = database.connection();
    let repository = RefinementRepository::new(connection);
    let job: Claim = serde_json::from_value(repository.claim(3).unwrap()).unwrap();
    for (stage, payload) in [
        ("category_prefetch", "first"),
        ("search_lexical_categories", "second"),
        ("category_prefetch", "third"),
    ] {
        repository
            .handle(RefinementRequest::Event {
                claim: job.clone(),
                stage: stage.into(),
                payload: payload.into(),
            })
            .unwrap();
    }
    let mut request = HistoryRequest {
        view: HistoryView::Events,
        target: None,
        query: "字".into(),
        state: Some("category_prefetch".into()),
        limit: 1,
        offset: 0,
    };
    let first: RefinementHistory =
        serde_json::from_value(repository.history(request.clone()).unwrap()).unwrap();
    assert!(first.has_more);
    assert_eq!(first.events.len(), 1);
    assert_eq!(first.events[0].payload, "third");
    assert_eq!(first.events[0].headword.as_deref(), Some("字"));
    assert!(first.events[0].timestamp_ms > 0);
    request.target = Some(job.target.clone());
    request.offset = 1;
    let second: RefinementHistory =
        serde_json::from_value(repository.history(request.clone()).unwrap()).unwrap();
    assert!(!second.has_more);
    assert_eq!(second.events.len(), 1);
    assert_eq!(second.events[0].payload, "first");
    assert!(second.events[0].id < first.events[0].id);
    request.target = Some("entry:999999".into());
    let missing: RefinementHistory =
        serde_json::from_value(repository.history(request).unwrap()).unwrap();
    assert!(missing.events.is_empty());
}

#[test]
fn refinement_preserves_statement_errors_until_wire_conversion() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    let error = repository
        .execute(
            "INSERT INTO missing_refinement_table VALUES (?)",
            QueryParameters::new(&[&1_i32]),
        )
        .unwrap_err();
    assert!(matches!(&error, NativeRefinementError::Statement(_)));
    let portable: RefinementError = error.into();
    assert!(
        matches!(portable, RefinementError::Database(message) if message.contains("missing_refinement_table"))
    );
}

#[test]
fn refinement_refuses_ambiguous_single_row_results() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    let error = repository
        .one("SELECT 1 AS id UNION ALL SELECT 2", QueryParameters::EMPTY)
        .unwrap_err();
    assert!(matches!(error, NativeRefinementError::Invalid(_)));
}
