use crate::word_sets::{self, UserWordSet};
use zipeek_application::practice::PracticeExerciseOptions;
use zipeek_application::practice::session::SessionLaunchRequest;
use zipeek_core::WordId;
use zipeek_exercises::material::MaterialPlan;
use zipeek_exercises::practice_draft::{PracticeDraft, VocabularySource};

use super::SessionLaunchError;

pub struct SessionLaunchSpec {
    request: SessionLaunchRequest,
    personal_words: Option<Vec<WordId>>,
}

impl SessionLaunchSpec {
    pub fn new(
        draft: PracticeDraft,
        sets: &Result<Vec<UserWordSet>, String>,
        options: PracticeExerciseOptions,
        matching_tolerance: u8,
        debug_load_ms: u32,
    ) -> Result<Self, SessionLaunchError> {
        let request = SessionLaunchRequest::new(draft, options, matching_tolerance, debug_load_ms)?;
        let personal_words = match &request.plan().vocabulary {
            Some(VocabularySource::PersonalSet { reference }) => {
                let sets = sets
                    .as_ref()
                    .map_err(|error| SessionLaunchError::WordSetsUnavailable(error.clone()))?;
                let ids = word_sets::practice_snapshot(sets, reference)
                    .map_err(SessionLaunchError::InvalidWordSet)?
                    .ok_or(SessionLaunchError::MissingWordSet)?;
                Some(
                    ids.iter()
                        .map(|id| WordId::try_from(i64::from(*id)))
                        .collect::<Result<Vec<_>, _>>()?,
                )
            }
            _ => None,
        };
        Ok(Self {
            request,
            personal_words,
        })
    }

    pub(super) fn request(&self) -> &SessionLaunchRequest {
        &self.request
    }
    pub(super) fn draft(&self) -> &PracticeDraft {
        self.request.draft()
    }
    pub(super) fn plan(&self) -> &MaterialPlan {
        self.request.plan()
    }
    pub(super) fn personal_words(&self) -> Option<&[WordId]> {
        self.personal_words.as_deref()
    }
}
