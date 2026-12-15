use super::super::PracticeExerciseOptions;
use super::super::{BuilderSentenceSnapshot, SentenceSnapshot, SessionVocabulary};
use super::{PracticeSession, PracticeSessionId, SessionRequirements};
use zipeek_exercises::material::MaterialPlan;
use zipeek_exercises::practice_draft::{PracticeDraft, SessionLength, VocabularySource};

use super::SessionPreparationError;

pub struct SessionLaunchRequest {
    draft: PracticeDraft,
    plan: MaterialPlan,
    options: PracticeExerciseOptions,
    rounds: usize,
    matching_tolerance: u8,
    #[cfg(debug_assertions)]
    debug_load_ms: u32,
}

impl SessionLaunchRequest {
    pub fn new(
        draft: PracticeDraft,
        options: PracticeExerciseOptions,
        matching_tolerance: u8,
        debug_load_ms: u32,
    ) -> Result<Self, SessionPreparationError> {
        if !draft.supports_local_vocabulary_session() {
            return Err(SessionPreparationError::UnsupportedSession);
        }
        let plan = MaterialPlan::from_draft(&draft)
            .map_err(|_| SessionPreparationError::UnsupportedSession)?;
        if plan.vocabulary.is_some() && !draft.supports_recall_review() {
            if draft.material.vocabulary.includes_recall() {
                return Err(SessionPreparationError::UnsupportedRecallReview);
            }
            if draft.material.vocabulary.includes_acquired() {
                return Err(SessionPreparationError::UnsupportedAcquiredVocabulary);
            }
        }
        draft
            .validate()
            .map_err(|_| SessionPreparationError::InvalidExerciseSettings)?;
        options.validate_for_launch(&draft)?;
        if matching_tolerance > 2 {
            return Err(SessionPreparationError::InvalidExerciseSettings);
        }
        #[cfg(debug_assertions)]
        if draft.has_exercise("test-exercise") && !(500..=60_000).contains(&debug_load_ms) {
            return Err(SessionPreparationError::InvalidExerciseSettings);
        }
        #[cfg(not(debug_assertions))]
        let _ = debug_load_ms;
        let rounds = if matches!(draft.length, SessionLength::Endless) {
            3
        } else {
            draft
                .length
                .resumable_rounds()
                .ok_or(SessionPreparationError::InvalidLength)?
        };
        if let Some(filters) = plan
            .vocabulary
            .as_ref()
            .and_then(VocabularySource::dictionary_filters)
        {
            SessionVocabulary::dictionary(filters.clone())?;
        }
        Ok(Self {
            draft,
            plan,
            options,
            rounds,
            matching_tolerance,
            #[cfg(debug_assertions)]
            debug_load_ms,
        })
    }

    pub fn draft(&self) -> &PracticeDraft {
        &self.draft
    }
    pub fn plan(&self) -> &MaterialPlan {
        &self.plan
    }
    pub fn options(&self) -> PracticeExerciseOptions {
        self.options
    }
    pub fn matching_tolerance(&self) -> u8 {
        self.matching_tolerance
    }
    #[cfg(debug_assertions)]
    pub fn debug_load_ms(&self) -> u32 {
        self.debug_load_ms
    }
    pub fn requirements(&self, catalogue: &[zipeek_db::practice::ExerciseDefinitionRecord]) -> Result<SessionRequirements, super::CatalogueRequirementsError> {
        SessionRequirements::for_launch(&self.draft, &self.plan, catalogue)
    }

    pub fn prepare(
        &self,
        id: PracticeSessionId,
        seed: u64,
        vocabulary: SessionVocabulary,
        sentences: Option<SentenceSnapshot>,
        builder_sentences: Option<BuilderSentenceSnapshot>,
    ) -> Result<PracticeSession, SessionPreparationError> {
        let mut session =
            PracticeSession::new(id, &self.draft.exercise_ids, self.rounds, seed, vocabulary)
                .map_err(SessionPreparationError::Preparation)?;
        session.sentences = sentences;
        session.builder_sentences = builder_sentences;
        session.configure_for_launch(self)?;
        Ok(session)
    }
}
