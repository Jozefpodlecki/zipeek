use zipeek_application::practice::PracticeExerciseOptions;
use crate::practice::recall_review::RecallReviewError;
use zipeek_application::practice::SessionVocabulary;
use crate::word_sets::{self, UserWordSet};
use zipeek_core::WordId;
use zipeek_exercises::material::MaterialPlan;
use zipeek_exercises::practice_draft::{PracticeDraft, SessionLength, VocabularySource};

use super::configuration::validate_options;
use super::SessionLaunchError;

pub struct SessionLaunchSpec {
    draft: PracticeDraft,
    plan: MaterialPlan,
    options: PracticeExerciseOptions,
    personal_words: Option<Vec<WordId>>,
    rounds: usize,
    matching_tolerance: u8,
    #[cfg(debug_assertions)]
    debug_load_ms: u32,
}

impl SessionLaunchSpec {
    pub fn new(
        draft: PracticeDraft,
        sets: &Result<Vec<UserWordSet>, String>,
        options: PracticeExerciseOptions,
        matching_tolerance: u8,
        debug_load_ms: u32,
    ) -> Result<Self, SessionLaunchError> {
        if !draft.supports_local_vocabulary_session() {
            return Err(SessionLaunchError::UnsupportedSession);
        }
        let plan = MaterialPlan::from_draft(&draft)
            .map_err(|_| SessionLaunchError::UnsupportedSession)?;
        if plan.vocabulary.is_some() && !draft.supports_recall_review() {
            match &draft.vocabulary {
                VocabularySource::RecallReview => {
                    return Err(RecallReviewError::UnsupportedExercise.into());
                }
                VocabularySource::AcquiredSet(_) => {
                    return Err(SessionLaunchError::AcquiredVocabulary(
                        "Choose local Matching or Multiple Choice for acquired vocabulary".into(),
                    ));
                }
                _ => {}
            }
        }
        draft.validate().map_err(|_| SessionLaunchError::InvalidExerciseSettings)?;
        validate_options(&draft, &options)?;
        if matching_tolerance > 2 {
            return Err(SessionLaunchError::InvalidExerciseSettings);
        }
        #[cfg(debug_assertions)]
        if draft.has_exercise("test-exercise") && !(500..=60_000).contains(&debug_load_ms) {
            return Err(SessionLaunchError::InvalidExerciseSettings);
        }
        #[cfg(not(debug_assertions))]
        let _ = debug_load_ms;
        let rounds = if matches!(draft.length, SessionLength::Endless) {
            3
        } else {
            draft.length.resumable_rounds().ok_or(SessionLaunchError::InvalidLength)?
        };
        if let Some(VocabularySource::Dictionary(filters)) = &plan.vocabulary {
            SessionVocabulary::dictionary(filters.clone())?;
        }
        let personal_words = match &plan.vocabulary {
            Some(VocabularySource::PersonalSet { reference }) => {
                let sets = sets.as_ref().map_err(|error| SessionLaunchError::WordSetsUnavailable(error.clone()))?;
                let ids = word_sets::practice_snapshot(sets, reference)
                    .map_err(SessionLaunchError::InvalidWordSet)?
                    .ok_or(SessionLaunchError::MissingWordSet)?;
                Some(ids.iter().map(|id| WordId::try_from(i64::from(*id))).collect::<Result<Vec<_>, _>>()?)
            }
            _ => None,
        };
        Ok(Self {
            draft,
            plan,
            options,
            personal_words,
            rounds,
            matching_tolerance,
            #[cfg(debug_assertions)]
            debug_load_ms,
        })
    }

    pub(super) fn draft(&self) -> &PracticeDraft { &self.draft }
    pub(super) fn plan(&self) -> &MaterialPlan { &self.plan }
    pub(super) fn options(&self) -> PracticeExerciseOptions { self.options }
    pub(super) fn personal_words(&self) -> Option<&[WordId]> { self.personal_words.as_deref() }
    pub(super) fn rounds(&self) -> usize { self.rounds }
    pub(super) fn matching_tolerance(&self) -> u8 { self.matching_tolerance }
    #[cfg(debug_assertions)]
    pub(super) fn debug_load_ms(&self) -> u32 { self.debug_load_ms }
}
