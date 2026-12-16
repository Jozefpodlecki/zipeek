use crate::word_sets::UserWordSet;
use std::collections::{BTreeMap, BTreeSet};
use zipeek_application::practice::PracticeExerciseOptions;
use zipeek_application::practice::session::SessionLaunchRequest;
use zipeek_core::WordId;
use zipeek_exercises::material::MaterialPlan;
use zipeek_exercises::practice_draft::{
    PracticeDraft, VocabularyCollectionRef, VocabularyMaterial,
};

use super::SessionLaunchError;

pub struct SessionLaunchSpec {
    request: SessionLaunchRequest,
    personal_collections: BTreeMap<VocabularyCollectionRef, BTreeSet<WordId>>,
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
        let personal_collections = request
            .plan()
            .vocabulary
            .as_ref()
            .map(|source| {
                collect_personal_collections(&VocabularyMaterial::from_source(source), sets)
            })
            .transpose()?
            .unwrap_or_default();
        Ok(Self {
            request,
            personal_collections,
        })
    }

    pub fn validate_catalogue(&self, database: &zipeek_services::dictionary::Database) -> Result<(), SessionLaunchError> {
        for code in &self.draft().exercise_ids {
            if cfg!(debug_assertions) && code == "test-exercise" {
                continue;
            }
            let definition = database.exercise_catalogue().find(code)
                .ok_or_else(|| SessionLaunchError::UnregisteredExercise(code.clone()))?;
            zipeek_application::practice::ExerciseConfiguration::for_launch(code, &self.request)
                .validate_catalogue(definition)?;
        }
        Ok(())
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
    pub(super) fn personal_collections(
        &self,
    ) -> &BTreeMap<VocabularyCollectionRef, BTreeSet<WordId>> {
        &self.personal_collections
    }
}

fn collect_personal_collections(
    material: &VocabularyMaterial,
    sets: &Result<Vec<UserWordSet>, String>,
) -> Result<BTreeMap<VocabularyCollectionRef, BTreeSet<WordId>>, SessionLaunchError> {
    let mut collections = BTreeMap::new();
    for reference in &material.collections {
        if let VocabularyCollectionRef::Personal(id) = reference {
            let sets = sets
                .as_ref()
                .map_err(|error| SessionLaunchError::WordSetsUnavailable(error.clone()))?;
            let set = sets
                .iter()
                .find(|set| set.id.as_str() == id.as_str())
                .ok_or(SessionLaunchError::MissingWordSet)?;
            let words = set
                .word_ids
                .iter()
                .map(|id| WordId::try_from(i64::from(*id)))
                .collect::<Result<BTreeSet<_>, _>>()?;
            collections.insert(reference.clone(), words);
        }
    }
    Ok(collections)
}
