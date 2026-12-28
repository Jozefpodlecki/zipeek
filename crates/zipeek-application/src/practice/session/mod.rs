use crate::preferences::EvidenceSubmission;
use chrono::Utc;

use std::collections::BTreeSet;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::definition::supports_resumable_session_host;
use zipeek_exercises::practice_queue::{Preparation, schedule};

mod error;
mod evidence;
mod generation;
mod generation_request;
pub use evidence::PendingEvidenceBatch;
pub use generation_request::{GenerationIdentity, SessionGenerationRequest};
mod identity;
pub use identity::{PracticeRoundId, PracticeSessionId};
mod model;
mod persistence;
mod transitions;
mod validation;

pub const SESSION_KEY_PREFIX: &str = "zipeek.practice.session.v1.";
pub const MAX_STORED_SESSION_BYTES: usize = 4 * 1024 * 1024;

pub fn session_storage_key(id: &str) -> Result<String, SessionStateError> {
    if !valid_session_id(id) {
        return Err(SessionStateError::InvalidId);
    }
    Ok(format!("{SESSION_KEY_PREFIX}{id}"))
}

use super::resumable_scores_supported;
use super::*;
pub use error::SessionStateError;
pub use model::{ExerciseReadiness, PracticeSession, PracticeStep};
use zipeek_pedagogy::learning::assessment::ExerciseOutcome;

impl PracticeSession {
    pub fn new(
        id: PracticeSessionId,
        exercises: &BTreeSet<String>,
        count: usize,
        seed: u64,
        vocabulary: SessionVocabulary,
    ) -> Result<Self, SessionStateError> {
        let scheduled = schedule(exercises, count, seed)
            .map_err(|error| SessionStateError::InvalidSchedule(format!("{error:?}")))?;
        let steps = scheduled
            .into_iter()
            .map(|exercise| PracticeStep {
                id: format!("{}:{}", id, exercise.ordinal),
                exercise_id: exercise.exercise_id.to_owned(),
                configuration_id: exercise.exercise_id.to_owned(),
                instance_seed: exercise.instance_seed,
                readiness: if exercise.preparation == Preparation::AiGenerated {
                    ExerciseReadiness::NeedsGeneration
                } else if !supports_resumable_session_host(exercise.exercise_id) {
                    ExerciseReadiness::Unavailable(
                        "A resumable session host is not implemented for this exercise".to_owned(),
                    )
                } else {
                    ExerciseReadiness::Ready
                },
                outcome: None,
                started_at: None,
                finished_at: None,
                learning_time: None,
                generated_instance: None,
                generation_attempt: 0,
                quiz_format: match exercise.exercise_id {
                    "matching" => Some(
                        ExerciseVariant::MatchingHanziMeaning
                            .seed_token()
                            .to_owned(),
                    ),
                    "multiple-choice" => Some(
                        ExerciseVariant::MultipleChoiceHanziMeaning
                            .seed_token()
                            .to_owned(),
                    ),
                    _ => None,
                },
                reverse_matching: false,
            })
            .collect();
        let mut session = Self {
            id,
            revision: 0,
            current: 0,
            material: vocabulary.material(),
            vocabulary,
            sentences: None,
            builder_sentences: None,
            exercise_configurations: exercises
                .iter()
                .map(|id| (id.clone(), ExerciseConfiguration::for_exercise(id)))
                .collect(),
            created_at: Utc::now(),
            started_at: None,
            session_mode: SessionMode::Fixed,
            scheduling_seed: seed,
            matching_mistake_tolerance: 0,
            recognition_policy: Default::default(),
            evidence_submission: Default::default(),
            evidence: Default::default(),
            completed_at: None,
            steps,
        };
        session.queue_generation(3);
        Ok(session)
    }

    pub fn configure_quiz_formats(
        &mut self,
        matching: &[ExerciseVariant],
        multiple_choice: &[ExerciseVariant],
        reverse_matching: bool,
    ) -> Result<(), SessionStateError> {
        for (exercise, variants) in [("matching", matching), ("multiple-choice", multiple_choice)] {
            if self.exercise_configurations.contains_key(exercise)
                && (variants.is_empty()
                    || variants
                        .iter()
                        .any(|variant| variant.is_mcq() != (exercise == "multiple-choice")))
            {
                return Err(SessionStateError::InvalidSchedule(format!(
                    "Invalid selected formats for {exercise}"
                )));
            }
        }
        if let Some(ExerciseConfiguration::Matching(options)) =
            self.exercise_configurations.get_mut("matching")
        {
            options.formats = matching
                .iter()
                .map(|variant| variant.seed_token().to_owned())
                .collect();
            options.reverse_matching = reverse_matching;
        }
        if let Some(ExerciseConfiguration::MultipleChoice(options)) =
            self.exercise_configurations.get_mut("multiple-choice")
        {
            options.formats = multiple_choice
                .iter()
                .map(|variant| variant.seed_token().to_owned())
                .collect();
        }
        Ok(())
    }

    pub fn initialize_schedule(&mut self) -> Result<(), SessionStateError> {
        if self.current != 0 || self.started_at.is_some() {
            return Err(SessionStateError::InvalidStoredSession);
        }
        for step in &mut self.steps {
            if step.exercise_id == "sentence-builder" && self.material.builder_sentences.generated()
            {
                step.readiness = ExerciseReadiness::NeedsGeneration;
            }
            let configuration = self
                .exercise_configurations
                .get(&step.configuration_id)
                .ok_or(SessionStateError::InvalidStoredSession)?;
            match configuration {
                ExerciseConfiguration::Matching(options) => {
                    step.quiz_format = Some(
                        options
                            .formats
                            .get((step.instance_seed as usize) % options.formats.len().max(1))
                            .ok_or(SessionStateError::InvalidStoredSession)?
                            .clone(),
                    );
                    step.reverse_matching = options.reverse_matching;
                }
                ExerciseConfiguration::MultipleChoice(options) => {
                    step.quiz_format = Some(
                        options
                            .formats
                            .get((step.instance_seed as usize) % options.formats.len().max(1))
                            .ok_or(SessionStateError::InvalidStoredSession)?
                            .clone(),
                    );
                }
                _ => {}
            }
        }
        self.replenish_endless_steps()?;
        self.queue_generation(3);
        self.validate()
    }

    pub fn replay(&self, id: PracticeSessionId, seed: u64) -> Result<Self, SessionStateError> {
        self.validate()?;
        if !self.is_completed() {
            return Err(SessionStateError::NotReady);
        }
        let exercises = self.exercise_configurations.keys().cloned().collect();
        let count = if self.session_mode.is_endless() {
            3
        } else {
            self.steps.len()
        };
        let mut session = Self::new(id, &exercises, count, seed, self.vocabulary.clone())?;
        session.exercise_configurations = self.exercise_configurations.clone();
        session.sentences = self.sentences.clone();
        session.builder_sentences = self.builder_sentences.clone();
        session.material = self.material.clone();
        session.session_mode = self.session_mode;
        session.matching_mistake_tolerance = self.matching_mistake_tolerance;
        session.initialize_schedule()?;
        Ok(session)
    }

    pub fn translation_direction(&self) -> &str {
        match self.exercise_configurations.get("sentence-translation") {
            Some(ExerciseConfiguration::SentenceTranslation(options)) => &options.direction,
            _ => "mixed",
        }
    }

    pub fn current_step(&self) -> Option<&PracticeStep> {
        self.steps.get(self.current)
    }

    pub fn submits_incrementally(&self) -> bool {
        self.session_mode.is_endless()
            || self.evidence_submission == EvidenceSubmission::Incremental
    }

    pub fn is_completed(&self) -> bool {
        self.current == self.steps.len()
    }
}

pub fn valid_session_id(id: &str) -> bool {
    id.parse::<PracticeSessionId>().is_ok()
}

mod codec;
pub use codec::{decode_stored_session, encode_stored_session};
mod inventory;
pub use inventory::{
    PracticeSessionInventory, SessionInventoryPort, completed_removal_allowed,
    ensure_new_session_allowed, inspect_inventory, inventory_keys_match,
};

mod history;
pub use history::{encode_evidence, encode_round, round_event_id};

mod recording;
pub use recording::{CompletionDisposition, RecordingPreference};
mod submission;
pub use submission::{
    EvidenceSubmissionError, EvidenceSubmissionPort, submit_completed, submit_incremental,
};

mod finalization;
pub use finalization::{SessionFinalizationPort, discard_with_history, finalize_history};

mod mutation;
pub use mutation::{SessionMutationKind, SessionMutationPort, mutate_session, restore_session};

mod storage_workflow;
pub use storage_workflow::{
    SessionStoragePort, clear_invalid_sessions, create_session, discard_session,
    remove_completed_session, save_session,
};

mod launch;
mod launch_configuration;
mod learning_preferences;
mod preparation_error;
mod replay;
mod requirements;

pub use launch::SessionLaunchRequest;
pub use learning_preferences::LearningPreferences;
pub use preparation_error::SessionPreparationError;
pub use replay::SessionReplayRequest;
pub use requirements::{
    CatalogueRequirementsError, GraphicMaterialCapability, SessionRequirements,
};

mod launch_material;
pub use launch_material::prepare_launch_sentences;
