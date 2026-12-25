use std::{collections::BTreeSet, rc::Rc};

use serde_json::{Value, json};
use zipeek_core::WordId;
use zipeek_exercises::practice_draft::PracticeDraft;

use super::{
    ExercisePreparation, PracticeExerciseOptions, PracticeProfile, PracticeProfileError,
    PreparationStatus, SessionVocabulary, decode_profiles, encode_profiles, remove_profile,
    same_preparation, save_profile, session::*,
};

fn session(exercise: &str) -> PracticeSession {
    PracticeSession::new(
        "018f0000-0000-7000-8000-000000000001".parse().unwrap(),
        &BTreeSet::from([exercise.to_owned()]),
        2,
        17,
        SessionVocabulary::snapshot((1..=10).map(|id| WordId::try_from(id).unwrap()).collect())
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn preparation_rejects_replaced_duplicate_and_cancelled_completions() {
    let mut lifecycle = ExercisePreparation::default();
    let saved = session("multiple-choice");
    assert!(lifecycle.request(Rc::new(saved.clone())));
    let first = lifecycle.ticket();
    assert!(!lifecycle.request(Rc::new(saved.clone())));
    assert_eq!(first, lifecycle.ticket());
    let mut replacement = saved;
    replacement.steps[0].instance_seed += 1;
    assert!(lifecycle.request(Rc::new(replacement)));
    assert!(!lifecycle.resolve(first, true));
    assert!(lifecycle.resolve(lifecycle.ticket(), true));
    assert!(!lifecycle.resolve(lifecycle.ticket(), false));
    assert_eq!(lifecycle.status(), PreparationStatus::Ready);
    lifecycle.cancel();
    assert!(!lifecycle.resolve(first, true));
    assert_eq!(lifecycle.status(), PreparationStatus::Empty);
}

#[test]
fn preparation_failure_retries_with_a_new_ticket_and_generation_waits() {
    let mut lifecycle = ExercisePreparation::default();
    lifecycle.request(Rc::new(session("multiple-choice")));
    let ticket = lifecycle.ticket();
    assert!(lifecycle.resolve(ticket, false));
    assert_eq!(lifecycle.status(), PreparationStatus::Failed);
    assert!(lifecycle.retry());
    assert_ne!(ticket, lifecycle.ticket());
    assert!(!lifecycle.resolve(ticket, true));
    lifecycle.request(Rc::new(session("story-builder")));
    assert_eq!(lifecycle.status(), PreparationStatus::WaitingForGeneration);
    assert!(!lifecycle.resolve(lifecycle.ticket(), true));
    assert!(!lifecycle.retry());
}

#[test]
fn preparation_equivalence_includes_material_but_ignores_progress_revision() {
    let original = session("multiple-choice");
    let mut updated = original.clone();
    updated.revision += 1;
    assert!(same_preparation(&original, &updated));
    updated.material.narrative_grammar = updated.material.narrative_grammar.toggle(130);
    assert!(!same_preparation(&original, &updated));
}

#[test]
fn generation_admission_serializes_work_and_rejects_completed_or_replaced_sessions() {
    let saved = session("story-builder");
    let request = saved.admit_generation().unwrap().unwrap();
    assert!(request.identity.accepts(&request.started));
    assert!(request.started.admit_generation().unwrap().is_none());
    let mut replacement = request.started.clone();
    replacement.id = "018f0000-0000-7000-8000-000000000002"
        .parse::<PracticeSessionId>()
        .unwrap();
    assert!(!request.identity.accepts(&replacement));
    let mut completed = request.started.clone();
    completed.current = completed.steps.len();
    assert!(!request.identity.accepts(&completed));
    assert!(completed.admit_generation().unwrap().is_none());
    assert_eq!(
        completed.generation_failed(request.identity.step_id(), 1, "failure".to_owned()),
        Err(SessionStateError::AlreadyFinished)
    );
    let mut recovered = request.started.clone();
    recovered.recover_interrupted_generation();
    let retry = recovered.admit_generation().unwrap().unwrap();
    assert!(!request.identity.accepts(&retry.started));
    assert!(retry.identity.accepts(&retry.started));
    assert_eq!(
        retry.started.steps[0].readiness,
        ExerciseReadiness::Generating
    );
}

fn profile(name: &str) -> PracticeProfile {
    PracticeProfile::capture(
        name,
        false,
        &PracticeDraft::default(),
        PracticeExerciseOptions::default(),
    )
    .unwrap()
}

#[test]
fn profiles_round_trip_restore_and_replace_case_insensitive_names() {
    let original = profile("Daily");
    let encoded = encode_profiles(&[original.clone()]).unwrap();
    let decoded = decode_profiles(&encoded).unwrap();
    assert_eq!(decoded, vec![original]);
    assert_eq!(
        decoded[0].restore().unwrap(),
        (
            PracticeDraft::default(),
            PracticeExerciseOptions::default(),
            false
        )
    );
    let mut saved = decoded;
    save_profile(&mut saved, profile("daily")).unwrap();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].name, "daily");
    remove_profile(&mut saved, "DAILY").unwrap();
    assert!(saved.is_empty());
    assert!(matches!(
        remove_profile(&mut saved, "Daily"),
        Err(PracticeProfileError::NotFound)
    ));
}

#[test]
fn profiles_reject_duplicate_names_formats_and_unknown_tokens() {
    assert!(matches!(
        encode_profiles(&[profile("Daily"), profile("daily")]),
        Err(PracticeProfileError::DuplicateName)
    ));
    let mut value: Value = serde_json::to_value([profile("Daily")]).unwrap();
    value[0]["matching_formats"] = json!(["unknown-format"]);
    assert!(matches!(
        decode_profiles(&value.to_string()),
        Err(PracticeProfileError::UnknownFormat(_))
    ));
    let mut value = serde_json::to_value([profile("Daily")]).unwrap();
    let token = value[0]["matching_formats"][0].clone();
    value[0]["matching_formats"] = json!([token, token]);
    assert!(matches!(
        decode_profiles(&value.to_string()),
        Err(PracticeProfileError::IncompatibleFormats)
    ));
}

#[test]
fn invalid_profile_mutation_preserves_the_existing_collection() {
    let mut saved = vec![profile("Daily")];
    let mut invalid = profile("Daily");
    invalid.name.clear();
    assert!(save_profile(&mut saved, invalid).is_err());
    assert_eq!(saved, vec![profile("Daily")]);
    assert!(matches!(
        decode_profiles("{"),
        Err(PracticeProfileError::Json(_))
    ));
}

#[test]
fn preparation_rejects_changed_committed_evidence_but_not_lookahead_progress() {
    use zipeek_pedagogy::learning::assessment::ExerciseOutcome;
    let mut original = session("multiple-choice");
    original.current = 1;
    original.steps[0].outcome = Some(ExerciseOutcome::Completed);
    let mut desired = original.clone();
    desired.revision += 1;
    assert!(same_preparation(&original, &desired));
    desired.steps[0].outcome = Some(ExerciseOutcome::Skipped);
    assert!(!same_preparation(&original, &desired));
}
