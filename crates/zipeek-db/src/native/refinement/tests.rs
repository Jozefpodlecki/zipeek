use super::{NativeRefinementError, RefinementRepository};
use crate::dictionary;
use crate::native::QueryParameters;
use crate::native::{Connection, GeneratorDatabase, Parameters};
use crate::refinement::*;
use zipeek_core::cedict::normalize_pronunciation;
use zipeek_data_protocol::{LexicalEntry, ReviewStatus};
use zipeek_data_protocol::difficulty::{DifficultyCalibration, DifficultyFramework, DifficultyLevel, DifficultyMetricDraft, DifficultyMetrics, VocabularyDifficultyInput};

pub(super) fn fixture() -> GeneratorDatabase {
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
            capability: RefinementCapability::Lexical,
            max_attempts: 3,
            entry_id: 2,
        })
        .unwrap();
    assert!(missing.is_null());
    let selected: Claim = serde_json::from_value(
        repository
            .handle(RefinementRequest::ClaimEntry {
                capability: RefinementCapability::Lexical,
                max_attempts: 3,
                entry_id: 1,
            })
            .unwrap(),
    )
    .unwrap();
    assert_eq!(selected.lexical_entry_id(), Some(1));
    assert!(
        repository
            .handle(RefinementRequest::ClaimEntry {
                capability: RefinementCapability::Lexical,
                max_attempts: 3,
                entry_id: 1
            })
            .unwrap()
            .is_null()
    );
    assert!(repository.claim(RefinementCapability::Lexical, 3).unwrap().is_null());
}

#[test]
fn selected_claim_does_not_exhaust_unrelated_jobs() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    repository.execute("UPDATE refinement_jobs SET attempts = 3 WHERE entry_id = 1", QueryParameters::EMPTY).unwrap();
    assert!(repository.handle(RefinementRequest::ClaimEntry { capability: RefinementCapability::Lexical, max_attempts: 3, entry_id: 2 }).unwrap().is_null());
    assert_eq!(repository.one("SELECT state FROM refinement_jobs WHERE entry_id = 1", QueryParameters::EMPTY).unwrap()["state"], "pending");
    assert!(repository.claim(RefinementCapability::Lexical, 3).unwrap().is_null());
    assert_eq!(repository.one("SELECT state FROM refinement_jobs WHERE entry_id = 1", QueryParameters::EMPTY).unwrap()["state"], "failed");
}

pub(super) fn changes(connection: &Connection) -> LexicalChangeSet {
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

pub(super) fn attribution() -> Attribution {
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
    let claim: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
    assert!(repository.claim(RefinementCapability::Lexical, 3).unwrap().is_null());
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
                "SELECT count(*) AS count FROM refinement_changes",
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
    let claim: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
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
                "SELECT count(*) AS count FROM refinement_changes",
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
    let claim: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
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
    let first: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
    repository.initialize().unwrap();
    let second: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
    assert_eq!(second.attempt, first.attempt + 1);
    assert!(repository.claim_matches(&first).is_err());
    repository
        .commit(&second, changes(connection), attribution(), 20)
        .unwrap();
    repository.initialize().unwrap();
    assert!(repository.claim(RefinementCapability::Lexical, 3).unwrap().is_null());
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
    let first: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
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
            "SELECT priority FROM refinement_jobs WHERE target = 'entry:1'",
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
    let first: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
    repository
        .handle(RefinementRequest::Finish {
            claim: first.clone(),
            state: JobOutcome::Interrupted,
            decision: None,
            error: Some("stop".into()),
            retry_after_ms: 0,
            latency_ms: 20,
        })
        .unwrap();
    assert_eq!(repository.one("SELECT state FROM refinement_attempts WHERE target = 'entry:1' AND attempt = 1", QueryParameters::EMPTY).unwrap()["state"], "interrupted");
    let second: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
    assert_eq!(first.target, second.target);
    assert_eq!(first.attempt + 1, second.attempt);
    assert!(repository.claim_matches(&first).is_err());
}

#[test]
fn history_accepts_headword_and_decodes_typed_change_contract() {
    let database = fixture();
    let connection = database.connection();
    let repository = RefinementRepository::new(connection);
    let first: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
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
                    capability: None,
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
    assert_eq!(history.jobs[0].committed_changes, 1);
    assert_eq!(history.jobs[0].active_changes, 1);
    assert_eq!(history.jobs[0].summary.as_ref().unwrap().glosses_updated, 1);
    assert_eq!(history.jobs[0].outcome, Some(crate::refinement::RefinementOutcome::Modified));
    assert!(!history.has_more);
    assert!(history.attempts.is_empty());
    assert!(history.changes.is_empty());
    assert!(history.events.is_empty());
    let details: RefinementHistory = serde_json::from_value(
        repository
            .handle(RefinementRequest::History {
                request: HistoryRequest {
                    capability: None,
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
                    capability: None,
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
        repository.one("SELECT state,attempts,error FROM refinement_jobs WHERE target = 'source:1:1'", QueryParameters::EMPTY).unwrap()
    };
    assert_eq!(source()["state"], "blocked");
    assert_eq!(source()["attempts"], 0);
    assert_eq!(source()["error"], SOURCE_MUTATION_BLOCKED_REASON);
    repository.execute("UPDATE refinement_jobs SET state = 'deferred', priority = 20, attempts = 1, error = 'old deferral' WHERE target = 'source:1:1'", QueryParameters::EMPTY).unwrap();
    repository.execute("INSERT INTO refinement_attempts (target,attempt,state,error,finished_at) VALUES ('source:1:1',1,'deferred','old deferral',current_timestamp)", QueryParameters::EMPTY).unwrap();
    repository.initialize().unwrap();
    assert_eq!(source()["state"], "blocked");
    assert_eq!(source()["attempts"], 1);
    assert_eq!(
        repository
            .one(
                "SELECT state,error FROM refinement_attempts WHERE target = 'source:1:1'",
                QueryParameters::EMPTY
            )
            .unwrap()["error"],
        "old deferral"
    );
    repository
        .handle(RefinementRequest::Retry { capability: RefinementCapability::Lexical, target: None })
        .unwrap();
    assert_eq!(source()["state"], "blocked");
    let next: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
    assert_eq!(next.lexical_entry_id(), Some(1));
    assert!(repository.claim(RefinementCapability::Lexical, 3).unwrap().is_null());
    let history: RefinementHistory = serde_json::from_value(
        repository
            .history(HistoryRequest {
                capability: None,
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
    let job: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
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
        capability: None,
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

#[test]
fn final_retry_is_settled_as_failed_without_another_claim() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    for attempt in 1..=4 {
        let claim: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 4).unwrap()).unwrap();
        assert_eq!(claim.attempt, attempt);
        let settled: JobOutcome = serde_json::from_value(
            repository.handle(RefinementRequest::Finish {
                claim,
                state: JobOutcome::RetryScheduled,
                decision: None,
                error: Some("fixture failure".into()),
                retry_after_ms: 0,
                latency_ms: 20,
            }).unwrap(),
        ).unwrap();
        let expected = if attempt == 4 { "failed" } else { "retry_scheduled" };
        assert_eq!(settled.code(), expected);
        let job = repository.one(
            "SELECT state, retry_at IS NULL AS no_retry FROM refinement_jobs WHERE entry_id = 1",
            QueryParameters::EMPTY,
        ).unwrap();
        assert_eq!(job["state"], expected);
        assert_eq!(job["no_retry"], attempt == 4);
        let row = repository.one(
            "SELECT state, error FROM refinement_attempts WHERE target = 'entry:1' AND attempt = $1",
            QueryParameters::new(&[&attempt]),
        ).unwrap();
        assert_eq!(row["state"], expected);
        assert_eq!(row["error"], "fixture failure");
    }
    assert!(repository.claim(RefinementCapability::Lexical, 4).unwrap().is_null());
}

#[test]
fn unchanged_outcome_survives_event_deletion() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    let claim: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
    repository.handle(RefinementRequest::Event {
        claim: claim.clone(),
        stage: "unchanged".into(),
        payload: "fixture".into(),
    }).unwrap();
    repository.handle(RefinementRequest::Finish {
        claim,
        state: JobOutcome::Completed,
        decision: Some(RefinementDecision {
            outcome: RefinementOutcome::Unchanged,
            rationale: "Existing meaning verified".into(),
            attribution: attribution(),
        }),
        error: None,
        retry_after_ms: 0,
        latency_ms: 20,
    }).unwrap();
    repository.execute("DELETE FROM refinement_events", QueryParameters::EMPTY).unwrap();
    let history: RefinementHistory = serde_json::from_value(repository.history(HistoryRequest {
        capability: None,
        view: HistoryView::Attempted,
        target: Some("entry:1".into()),
        query: String::new(),
        state: None,
        limit: 5,
        offset: 0,
    }).unwrap()).unwrap();
    assert_eq!(history.jobs[0].outcome, Some(RefinementOutcome::Unchanged));
    assert_eq!(history.jobs[0].rationale.as_deref(), Some("Existing meaning verified"));
    assert_eq!(history.attempts[0].outcome, Some(RefinementOutcome::Unchanged));
    assert!(history.changes.is_empty());
    assert!(history.events.is_empty());
}

#[test]
fn no_op_change_set_does_not_increment_revision_or_create_audit_record() {
    let database = fixture();
    let connection = database.connection();
    let repository = RefinementRepository::new(connection);
    let claim: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
    let mut patch = changes(connection);
    patch.senses = repository.senses(1).unwrap();
    let result = repository.commit(&claim, patch, attribution(), 20).unwrap();
    assert_eq!(result["committed"], false);
    assert_eq!(result["revision"], 0);
    let history: RefinementHistory = serde_json::from_value(repository.history(HistoryRequest {
        capability: None,
        view: HistoryView::Attempted,
        target: Some("entry:1".into()),
        query: String::new(),
        state: None,
        limit: 5,
        offset: 0,
    }).unwrap()).unwrap();
    assert_eq!(history.jobs[0].outcome, Some(RefinementOutcome::Unchanged));
    assert!(history.changes.is_empty());
    assert_eq!(repository.entry(1).unwrap()["entry"]["revision"], 0);
}

#[test]
fn obsolete_refinement_schema_is_rejected_without_migration() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    repository.execute(
        "ALTER TABLE refinement_changes DROP COLUMN summary",
        QueryParameters::EMPTY,
    ).unwrap();
    let result = repository.initialize();
    assert!(matches!(result, Err(NativeRefinementError::Invalid(message)) if message.contains("regenerate")));
}

#[test]
fn obsolete_queue_schema_is_rejected_without_rewriting_existing_jobs() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    repository.execute("DROP TABLE refinement_jobs", QueryParameters::EMPTY).unwrap();
    repository.execute(
        "CREATE TABLE lexical_refinement_jobs (target VARCHAR PRIMARY KEY, state VARCHAR NOT NULL)",
        QueryParameters::EMPTY,
    ).unwrap();
    repository.execute(
        "INSERT INTO lexical_refinement_jobs VALUES ('entry:1','completed')",
        QueryParameters::EMPTY,
    ).unwrap();
    assert!(matches!(repository.initialize(), Err(NativeRefinementError::Invalid(message)) if message.contains("regenerate")));
    assert_eq!(repository.one("SELECT count(*) AS count FROM information_schema.tables WHERE table_name = 'refinement_jobs'", QueryParameters::EMPTY).unwrap()["count"], 0);
    assert_eq!(repository.one("SELECT state FROM lexical_refinement_jobs WHERE target = 'entry:1'", QueryParameters::EMPTY).unwrap()["state"], "completed");
}

#[test]
fn incomplete_registry_is_rejected_without_reseeding() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    repository.execute(
        "DELETE FROM refinement_capability_targets WHERE capability_id = 4 AND target_type_id = 2",
        QueryParameters::EMPTY,
    ).unwrap();
    assert!(matches!(repository.initialize(), Err(NativeRefinementError::Invalid(message)) if message.contains("registry")));
    assert_eq!(repository.one(
        "SELECT count(*) AS count FROM refinement_capability_targets",
        QueryParameters::EMPTY,
    ).unwrap()["count"], 5);
}

#[test]
fn capability_scoping_preserves_existing_jobs_and_excludes_unimplemented_work() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    repository.execute(
        "INSERT INTO refinement_jobs (target,capability_id,target_type_id,entry_id,sense_id,state,priority,attempts) VALUES ('visual:sense:1:1',3,2,1,1,'pending',100,3)",
        QueryParameters::EMPTY,
    ).unwrap();
    assert!(repository.claim(RefinementCapability::VisualRepresentation, 3).is_err());
    let claim: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
    assert_eq!(claim.target, "entry:1");
    assert_eq!(claim.capability, RefinementCapability::Lexical);
    assert!(repository.claim(RefinementCapability::Lexical, 3).unwrap().is_null());
    assert_eq!(repository.one("SELECT state FROM refinement_jobs WHERE target = 'visual:sense:1:1'", QueryParameters::EMPTY).unwrap()["state"], "pending");
    let mut forged = claim.clone();
    forged.capability = RefinementCapability::VisualRepresentation;
    assert!(repository.claim_matches(&forged).is_err());
    assert!(matches!(
        repository.commit(&forged, changes(database.connection()), attribution(), 1),
        Err(NativeRefinementError::Conflict)
    ));
    let request = |stage| HistoryRequest {
        capability: Some(stage),
        view: HistoryView::Queue, target: None, query: String::new(), state: None, limit: 10, offset: 0,
    };
    let lexical: RefinementHistory = serde_json::from_value(repository.history(request(RefinementCapability::Lexical)).unwrap()).unwrap();
    let visual: RefinementHistory = serde_json::from_value(repository.history(request(RefinementCapability::VisualRepresentation)).unwrap()).unwrap();
    assert_eq!(lexical.jobs.len(), 1);
    assert_eq!(lexical.jobs[0].target, "entry:1");
    assert_eq!(visual.jobs.len(), 1);
    assert_eq!(visual.jobs[0].target, "visual:sense:1:1");
    assert_eq!(visual.jobs[0].capability, RefinementCapability::VisualRepresentation);
    assert_eq!(visual.jobs[0].sense_id, Some(1));
    let mut detail_request = request(RefinementCapability::VisualRepresentation);
    detail_request.target = Some("entry:1".into());
    let details: RefinementHistory = serde_json::from_value(
        repository.history(detail_request).unwrap(),
    ).unwrap();
    assert!(details.jobs.is_empty());
    assert!(details.attempts.is_empty());
    assert!(details.changes.is_empty());
    assert!(details.events.is_empty());
    let status: QueueStatus = serde_json::from_value(repository.status().unwrap()).unwrap();
    assert_eq!(status.capability_states.len(), 2);
    assert_eq!(status.states.iter().map(|item| item.count).sum::<u64>(), 2);
    repository.execute("UPDATE refinement_jobs SET state = 'failed' WHERE target = 'visual:sense:1:1'", QueryParameters::EMPTY).unwrap();
    repository.handle(RefinementRequest::Retry {
        capability: RefinementCapability::Lexical, target: None,
    }).unwrap();
    assert_eq!(repository.one("SELECT state FROM refinement_jobs WHERE target = 'visual:sense:1:1'", QueryParameters::EMPTY).unwrap()["state"], "failed");
}

#[test]
fn relational_job_identity_rejects_mismatched_capability_and_sense() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    for statement in [
        "INSERT INTO refinement_jobs (target,capability_id,target_type_id,entry_id,state) VALUES ('invalid-capability',99,1,1,'pending')",
        "INSERT INTO refinement_jobs (target,capability_id,target_type_id,entry_id,state) VALUES ('invalid-visual-entry',3,1,1,'pending')",
        "INSERT INTO refinement_jobs (target,capability_id,target_type_id,entry_id,sense_id,state) VALUES ('invalid-sense',3,2,1,2,'pending')",
        "INSERT INTO refinement_jobs (target,capability_id,target_type_id,state,snapshot_id) VALUES ('incomplete-source',1,3,'blocked',1)",
        "INSERT INTO refinement_jobs (target,capability_id,target_type_id,state,snapshot_id,record_id) VALUES ('missing-source',1,3,'blocked',1,2)",
        "INSERT INTO refinement_jobs (target,capability_id,target_type_id,entry_id,state) VALUES ('missing-sense',2,2,1,'pending')",
        "INSERT INTO refinement_jobs (target,capability_id,target_type_id,entry_id,sense_id,state) VALUES ('invalid-lexical-sense',1,2,1,1,'pending')",
    ] {
        assert!(repository.execute(statement, QueryParameters::EMPTY).is_err());
    }
    let claim: Claim = serde_json::from_value(
        repository.claim(RefinementCapability::Lexical, 3).unwrap(),
    ).unwrap();
    assert_eq!(claim.target, "entry:1");
    assert!(repository.claim_matches(&claim).is_ok());
}

#[test]
fn claim_rejects_noncanonical_job_key() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    repository.execute(
        "INSERT INTO refinement_jobs (target,capability_id,target_type_id,entry_id,state,priority) VALUES ('not-a-canonical-key',1,1,1,'pending',100)",
        QueryParameters::EMPTY,
    ).unwrap();
    assert!(repository.claim(RefinementCapability::Lexical, 3).is_err());
    assert_eq!(repository.one(
        "SELECT state FROM refinement_jobs WHERE target = 'not-a-canonical-key'",
        QueryParameters::EMPTY,
    ).unwrap()["state"], "pending");
}

fn seed_vocabulary_methodology(repository: &RefinementRepository<'_>) {
    let framework: DifficultyFramework = serde_json::from_str(include_str!("../../../../zipeek-data-compiler/data/difficulty/framework.json")).unwrap();
    let levels: Vec<DifficultyLevel> = serde_json::from_str(include_str!("../../../../zipeek-data-compiler/data/difficulty/scale.json")).unwrap();
    let vocabulary: DifficultyMetrics = serde_json::from_str(include_str!("../../../../zipeek-data-compiler/data/difficulty/vocabulary.json")).unwrap();
    let calibration: DifficultyCalibration = serde_json::from_str(include_str!("../../../../zipeek-data-compiler/data/difficulty/calibration.json")).unwrap();
    let id = &framework.id;
    let version = framework.version;
    repository.execute("INSERT INTO difficulty_frameworks VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)", QueryParameters::new(&[
        id, &version, &framework.reference_population, &framework.status, &u32::from(framework.minimum),
        &u32::from(framework.maximum), &u32::from(framework.minimum_weight_coverage), &framework.aggregation,
        &framework.rounding, &framework.missing_policy, &framework.weight_unit, &calibration.status,
    ])).unwrap();
    for level in levels {
        repository.execute("INSERT INTO difficulty_levels VALUES ($1,$2,$3,$4,$5)", QueryParameters::new(&[
            id, &version, &u32::from(level.score), &level.label, &level.description,
        ])).unwrap();
    }
    for (index, metric) in vocabulary.metrics.iter().enumerate() {
        let method = match metric.assessment_method {
            AssessmentMethod::Deterministic => "deterministic",
            AssessmentMethod::EditorialOrAi => "editorial_or_ai",
        };
        repository.execute("INSERT INTO difficulty_metrics VALUES ($1,$2,'vocabulary',$3,$4,$5,$6,$7)", QueryParameters::new(&[
            id, &version, &metric.id, &(index as u32 + 1), &u32::from(metric.weight), &method, &metric.description,
        ])).unwrap();
        for rubric in &metric.rubric {
            repository.execute("INSERT INTO difficulty_metric_rubrics VALUES ($1,$2,'vocabulary',$3,$4,$5)", QueryParameters::new(&[
                id, &version, &metric.id, &u32::from(rubric.score), &rubric.description,
            ])).unwrap();
        }
    }
    for (index, example) in calibration.examples.iter().enumerate().filter(|(_, example)| example.entity_type == vocabulary.entity_type) {
        let order = index as u32 + 1;
        repository.execute("INSERT INTO difficulty_calibration_examples VALUES ($1,$2,$3,'vocabulary',$4,$5,$6)", QueryParameters::new(&[
            id, &version, &order, &example.display, &example.meaning, &example.rationale,
        ])).unwrap();
        for (metric, score) in &example.scores {
            repository.execute("INSERT INTO difficulty_calibration_values VALUES ($1,$2,$3,'vocabulary',$4,$5)", QueryParameters::new(&[
                id, &version, &order, metric, &score.map(u32::from),
            ])).unwrap();
        }
    }
}

fn difficulty_drafts(research: &DifficultyResearch) -> DifficultyMetricDrafts {
    research.context.methodology.definition.metrics.iter()
        .filter(|metric| metric.assessment_method == AssessmentMethod::EditorialOrAi)
        .map(|metric| (metric.id.clone(), DifficultyMetricDraft {
            score: Some(2),
            rationale: "Synthetic fixture assessment".into(),
        }))
        .collect()
}

fn difficulty_attribution() -> Attribution {
    Attribution {
        contract: VOCABULARY_DIFFICULTY_CONTRACT.into(),
        ..attribution()
    }
}

#[test]
fn difficulty_commits_entry_and_exact_sense_with_partial_coverage() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    seed_vocabulary_methodology(&repository);
    repository.prepare_difficulty().unwrap();
    let entry: Claim = serde_json::from_value(repository.claim(RefinementCapability::Difficulty, 3).unwrap()).unwrap();
    assert_eq!(entry.target, "difficulty:entry:1");
    let research = repository.difficulty_research(&entry).unwrap();
    let canonical: LexicalEntry = serde_json::from_value(serde_json::json!({
        "id":1,"simplified":"字","traditional":"字","pinyin":"zì","kind":"word","review_status":"pending",
        "senses":[{"id":1,"glosses":["character"]}]
    })).unwrap();
    assert_eq!(research.context.input, VocabularyDifficultyInput::from_entry(&canonical, None, normalize_pronunciation).unwrap());
    let drafts = difficulty_drafts(&research);
    let mut invalid_drafts = drafts.clone();
    invalid_drafts.insert("frequency".into(), DifficultyMetricDraft { score: Some(2), rationale: "Unverified frequency".into() });
    assert!(matches!(repository.commit_difficulty(&entry, &research.input_sha256, invalid_drafts, difficulty_attribution(), 10), Err(NativeRefinementError::Invalid(_))));
    assert!(matches!(repository.commit_difficulty(&entry, &"0".repeat(64), drafts.clone(), difficulty_attribution(), 10), Err(NativeRefinementError::Conflict)));
    assert!(repository.difficulty_details(&entry.target).unwrap().is_none());
    assert!(matches!(repository.handle(RefinementRequest::Finish { claim: entry.clone(), state: JobOutcome::Completed, decision: None, error: None, retry_after_ms: 0, latency_ms: 10 }), Err(NativeRefinementError::Conflict)));
    repository.commit_difficulty(&entry, &research.input_sha256, drafts, difficulty_attribution(), 10).unwrap();
    let assessment = repository.difficulty_details(&entry.target).unwrap().unwrap();
    assert_eq!(assessment.assessed_weight, 80);
    assert_eq!(assessment.score_hundredths, None);
    assert_eq!(assessment.level, None);
    assert_eq!(assessment.review_status, ReviewStatus::Pending);
    assert!(assessment.input_current);
    assert_eq!(assessment.metrics.iter().find(|metric| metric.metric_id == "frequency").unwrap().score, None);
    assert_eq!(assessment.metrics.iter().find(|metric| metric.metric_id == "visual").unwrap().score, Some(2));
    let sense: Claim = serde_json::from_value(repository.claim(RefinementCapability::Difficulty, 3).unwrap()).unwrap();
    assert_eq!(sense.target, "difficulty:sense:1:1");
    let sense_research = repository.difficulty_research(&sense).unwrap();
    assert_eq!(sense_research.context.input.selected_sense_index, Some(0));
    assert_ne!(sense_research.input_sha256, research.input_sha256);
    repository.commit_difficulty(&sense, &sense_research.input_sha256, difficulty_drafts(&sense_research), difficulty_attribution(), 10).unwrap();
    assert!(repository.claim(RefinementCapability::Difficulty, 3).unwrap().is_null());
    let coverage = repository.difficulty_coverage().unwrap().unwrap();
    assert_eq!((coverage.entry_targets, coverage.sense_targets, coverage.current_pending, coverage.missing), (1, 1, 2, 0));
    assert_eq!((coverage.current_sense_visual, coverage.reviewed_sense_visual), (1, 0));
    repository.execute("UPDATE refinement_jobs SET state = 'pending' WHERE target = 'difficulty:entry:1'", QueryParameters::EMPTY).unwrap();
    let repeat: Claim = serde_json::from_value(repository.claim(RefinementCapability::Difficulty, 3).unwrap()).unwrap();
    repository.handle(RefinementRequest::Finish { claim: repeat.clone(), state: JobOutcome::Completed, decision: None, error: None, retry_after_ms: 0, latency_ms: 1 }).unwrap();
    let attempt = repository.one("SELECT outcome,provider,model FROM refinement_attempts WHERE target = $1 AND attempt = $2", QueryParameters::new(&[&repeat.target, &repeat.attempt])).unwrap();
    assert_eq!(attempt["outcome"], "unchanged");
    assert!(attempt["provider"].is_null() && attempt["model"].is_null());
}

#[test]
fn lexical_revision_requeues_stale_difficulty_without_overwriting_reviewed_sense() {
    let database = fixture();
    let repository = RefinementRepository::new(database.connection());
    seed_vocabulary_methodology(&repository);
    repository.prepare_difficulty().unwrap();
    for _ in 0..2 {
        let claim: Claim = serde_json::from_value(repository.claim(RefinementCapability::Difficulty, 3).unwrap()).unwrap();
        let research = repository.difficulty_research(&claim).unwrap();
        repository.commit_difficulty(&claim, &research.input_sha256, difficulty_drafts(&research), difficulty_attribution(), 10).unwrap();
    }
    repository.execute("UPDATE difficulty_assessments SET review_status = 'reviewed' WHERE sense_id = 1", QueryParameters::EMPTY).unwrap();
    let before = repository.difficulty_details("difficulty:sense:1:1").unwrap().unwrap();
    let lexical: Claim = serde_json::from_value(repository.claim(RefinementCapability::Lexical, 3).unwrap()).unwrap();
    repository.commit(&lexical, changes(database.connection()), attribution(), 10).unwrap();
    let coverage = repository.difficulty_coverage().unwrap().unwrap();
    assert_eq!(coverage.stale_or_unbound, 2);
    assert_eq!(coverage.current_sense_visual, 0);
    assert_eq!(repository.one("SELECT state FROM refinement_jobs WHERE target = 'difficulty:sense:1:1'", QueryParameters::EMPTY).unwrap()["state"], "deferred");
    let next: Claim = serde_json::from_value(repository.claim(RefinementCapability::Difficulty, 3).unwrap()).unwrap();
    assert_eq!(next.target, "difficulty:entry:1");
    let research = repository.difficulty_research(&next).unwrap();
    assert_eq!(next.revision, 1);
    assert!(matches!(repository.commit_difficulty(&next, &"0".repeat(64), difficulty_drafts(&research), difficulty_attribution(), 10), Err(NativeRefinementError::Conflict)));
    repository.commit_difficulty(&next, &research.input_sha256, difficulty_drafts(&research), difficulty_attribution(), 10).unwrap();
    repository.handle(RefinementRequest::Retry { capability: RefinementCapability::Difficulty, target: Some("difficulty:sense:1:1".into()) }).unwrap();
    let protected: Claim = serde_json::from_value(repository.claim(RefinementCapability::Difficulty, 3).unwrap()).unwrap();
    let research = repository.difficulty_research(&protected).unwrap();
    assert!(matches!(repository.commit_difficulty(&protected, &research.input_sha256, difficulty_drafts(&research), difficulty_attribution(), 10), Err(NativeRefinementError::Protected)));
    let after = repository.difficulty_details(&protected.target).unwrap().unwrap();
    assert!(!after.input_current);
    assert_eq!(after.input_sha256, before.input_sha256);
    assert_eq!(after.metrics, before.metrics);
    assert_eq!(after.review_status, ReviewStatus::Reviewed);
}
