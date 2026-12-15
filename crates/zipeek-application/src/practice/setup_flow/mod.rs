use super::{
    ExerciseOptionEdit, GrammarMaterialEdit, PracticeExerciseOptions,
};
use std::collections::BTreeSet;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::character_hunt::Difficulty as HuntDifficulty;
use zipeek_exercises::definition::{
    ExerciseId, configuration_tab, definition as exercise_definition,
};
use zipeek_exercises::material::{BuilderSentenceSource, SentenceSource};
use zipeek_exercises::practice_draft::{
    DraftError, HskBand, MatchingColumnOrder, PracticeDraft, SessionLength, TranslationDirection,
    VocabularySource,
};


mod catalogue;
mod navigation;
mod step;
pub use step::PracticeStep;
mod vocabulary;

pub use navigation::SetupNavigation;
pub use vocabulary::PracticeRouteSource;
use vocabulary::{hsk_standard, select_hsk_standard, toggle_hsk_band};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExerciseStage {
    Choose,
    Configure,
}

#[derive(Clone, PartialEq)]
pub struct PracticeSetupFlow {
    pub draft: PracticeDraft,
    pub navigation: SetupNavigation,
    pub hsk_standard: u8,
    pub exercise_options: PracticeExerciseOptions,
    #[cfg(debug_assertions)]
    pub debug_load_ms: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum PracticeSetupError {
    #[error("Invalid Practice draft: {0:?}")]
    Draft(DraftError),
    #[error(transparent)]
    Catalogue(#[from] super::CatalogueConfigurationError),
}

impl From<DraftError> for PracticeSetupError {
    fn from(error: DraftError) -> Self {
        Self::Draft(error)
    }
}

pub enum PracticeSetupAction {
    SelectPath {
        advanced: bool,
        retained_exercises: BTreeSet<String>,
    },
    LoadProfile {
        draft: PracticeDraft,
        options: PracticeExerciseOptions,
        advanced: bool,
    },
    SelectStep(PracticeStep),
    SelectExerciseStage(ExerciseStage),
    Back,
    Continue,
    ToggleExercise {
        id: &'static str,
        can_add: bool,
    },
    SetExercises {
        ids: Vec<&'static str>,
        selected: bool,
    },
    #[cfg(debug_assertions)]
    SetDebugLoadMs(u32),
    SelectTab(&'static str),
    SetVocabulary(VocabularySource),
    SetSentenceSource(SentenceSource),
    SetBuilderSentenceSource(BuilderSentenceSource),
    ToggleHskBand(HskBand),
    SelectHskStandard(u8),
    ToggleFormat(ExerciseVariant),
    SetMatchingColumnOrder(MatchingColumnOrder),
    SetLength(SessionLength),
    SetTranslationDirection(TranslationDirection),
    SetHuntDifficulty(HuntDifficulty),
    EditOptions(ExerciseOptionEdit),
    ApplyCatalogueConfiguration(super::ExerciseConfiguration),
    EditGrammarMaterial(GrammarMaterialEdit),
}

impl PracticeSetupFlow {
    pub fn has_debug_test(&self) -> bool {
        cfg!(debug_assertions) && self.draft.has_exercise("test-exercise")
    }

    pub fn test_duration_ms(&self) -> u32 {
        #[cfg(debug_assertions)]
        {
            self.debug_load_ms
        }
        #[cfg(not(debug_assertions))]
        {
            5_000
        }
    }

    fn normalize_session_length(&mut self) {
        if matches!(self.draft.length, SessionLength::Endless)
            && !self.draft.supports_endless_session()
        {
            self.draft.length = SessionLength::Fixed(5);
        }
    }

    fn preferred_configuration_tab(&self) -> &'static str {
        self.draft
            .configuration_tabs()
            .into_iter()
            .find(|tab| *tab != "general")
            .unwrap_or("matching")
    }

    pub fn with_source(source: Option<PracticeRouteSource>) -> Self {
        let mut draft = PracticeDraft::default();
        draft.exercise_ids.clear();
        draft.length = SessionLength::Fixed(5);
        let mut exercise_options = PracticeExerciseOptions::default();
        match source {
            Some(PracticeRouteSource::Acquired(id)) => {
                draft.material.vocabulary = VocabularySource::AcquiredSet(id);
                draft
                    .exercise_ids
                    .insert(ExerciseId::Matching.as_str().to_owned());
                exercise_options.matching_show_pinyin = false;
                exercise_options.matching_play_hanzi_audio = false;
            }
            Some(PracticeRouteSource::RecallReview) => {
                draft.material.vocabulary = VocabularySource::RecallReview;
                draft
                    .exercise_ids
                    .insert(ExerciseId::MultipleChoice.as_str().to_owned());
            }
            Some(PracticeRouteSource::Personal(reference)) => {
                draft.material.vocabulary = VocabularySource::PersonalSet { reference };
            }
            None => {}
        }
        Self {
            draft,
            hsk_standard: 3,
            navigation: SetupNavigation::default(),
            exercise_options,
            #[cfg(debug_assertions)]
            debug_load_ms: 5_000,
        }
    }
}

impl PracticeSetupFlow {
    pub fn transition(&self, action: PracticeSetupAction) -> Result<Self, PracticeSetupError> {
        let mut next = self.clone();
        match action {
            PracticeSetupAction::LoadProfile {
                draft,
                options,
                advanced,
            } => {
                next.hsk_standard = hsk_standard(&draft.material.vocabulary);
                next.draft = draft;
                next.exercise_options = options;
                next.navigation.enter(PracticeStep::Summary, advanced);
                next.navigation.active_tab = next.preferred_configuration_tab();
            }
            PracticeSetupAction::SelectPath { advanced, retained_exercises } => {
                if !advanced {
                    next.draft.exercise_ids.retain(|id| retained_exercises.contains(id));
                    next.normalize_session_length();
                    next.navigation.active_tab = next.preferred_configuration_tab();
                }
                next.navigation.enter(PracticeStep::Exercises, advanced);
            }
            PracticeSetupAction::SelectStep(step) => {
                if !next.navigation.select_step(step) {
                    return Ok(self.clone());
                }
            }
            PracticeSetupAction::SelectExerciseStage(stage) => {
                if !next
                    .navigation
                    .select_exercise_stage(stage, !next.draft.exercise_ids.is_empty())
                {
                    return Ok(self.clone());
                }
            }
            PracticeSetupAction::Back => next.navigation.back(),
            PracticeSetupAction::Continue => {
                if !next
                    .navigation
                    .continue_to_next_step(!next.draft.exercise_ids.is_empty())
                {
                    return Ok(self.clone());
                }
            }
            PracticeSetupAction::ToggleExercise { id, can_add } => {
                if exercise_definition(id).is_none()
                    || (!next.draft.has_exercise(id) && !can_add)
                {
                    return Ok(self.clone());
                }
                next.draft.toggle_exercise(id)?;
                next.normalize_session_length();
                if next.draft.has_exercise(id) {
                    next.navigation.active_tab = configuration_tab(id);
                } else if !next
                    .draft
                    .configuration_tabs()
                    .contains(&next.navigation.active_tab)
                {
                    next.navigation.active_tab = next.preferred_configuration_tab();
                }
            }
            PracticeSetupAction::SetExercises { ids, selected } => {
                for id in ids {
                    if exercise_definition(id).is_none() {
                        continue;
                    }
                    if selected {
                        next.draft.exercise_ids.insert(id.to_owned());
                    } else {
                        next.draft.exercise_ids.remove(id);
                    }
                }
                next.normalize_session_length();
                if !next
                    .draft
                    .configuration_tabs()
                    .contains(&next.navigation.active_tab)
                {
                    next.navigation.active_tab = next.preferred_configuration_tab();
                }
                if next.draft.exercise_ids.is_empty() {
                    next.navigation.exercise_stage = ExerciseStage::Choose;
                }
            }
            PracticeSetupAction::SelectTab(tab) => {
                if !next.draft.configuration_tabs().contains(&tab) {
                    return Ok(self.clone());
                }
                next.navigation.active_tab = tab;
            }
            #[cfg(debug_assertions)]
            PracticeSetupAction::SetDebugLoadMs(duration) => {
                if (500..=60_000).contains(&duration) {
                    next.debug_load_ms = duration;
                }
            }
            PracticeSetupAction::SetVocabulary(source) => next.draft.material.vocabulary = source,
            PracticeSetupAction::SetSentenceSource(source) => {
                next.draft.material.sentences = source
            }
            PracticeSetupAction::SetBuilderSentenceSource(source) => {
                next.draft.material.builder_sentences = source
            }
            PracticeSetupAction::ToggleHskBand(band) => {
                toggle_hsk_band(&mut next.draft, band);
            }
            PracticeSetupAction::SelectHskStandard(system) => {
                if !matches!(system, 0 | 2 | 3) {
                    return Ok(self.clone());
                }
                if system != 0 && !select_hsk_standard(&mut next.draft, system) {
                    return Ok(self.clone());
                }
                next.hsk_standard = system;
            }
            PracticeSetupAction::ToggleFormat(variant) => {
                let enabled = !next.draft.selected_formats().contains(&variant);
                next.draft.set_format(variant, enabled)?;
            }
            PracticeSetupAction::SetMatchingColumnOrder(order) => {
                next.draft.matching_column_order = order;
            }
            PracticeSetupAction::SetLength(length) => {
                if matches!(length, SessionLength::Endless)
                    && !next.draft.supports_endless_session()
                {
                    return Ok(self.clone());
                }
                next.draft.length = length;
            }
            PracticeSetupAction::SetTranslationDirection(direction) => {
                next.draft.translation.direction = direction;
            }
            PracticeSetupAction::SetHuntDifficulty(difficulty) => {
                next.draft.hunt_difficulty = difficulty
            }
            PracticeSetupAction::EditOptions(edit) => next.exercise_options.apply_edit(edit),
            PracticeSetupAction::ApplyCatalogueConfiguration(configuration) => {
                next.apply_catalogue_configuration(configuration)?;
            }
            PracticeSetupAction::EditGrammarMaterial(edit) => {
                next.draft.material.apply_grammar_material(edit)
            }
        }
        Ok(next)
    }
}
