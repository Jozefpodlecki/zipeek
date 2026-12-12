use std::collections::BTreeSet;

use zipeek_core::material::SentenceSetId;

use crate::definition::{
    DEFINITIONS, ExerciseDefinition, ExternalService, VerdictAuthority, definition,
};
use crate::practice_draft::{PracticeDraft, VocabularySource};

use super::PreparationKind;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum SentenceSource {
    PersonalSet(SentenceSetId),
    AllSaved,
    #[default]
    GeneratedFromVocabulary,
}

impl SentenceSource {
    pub fn is_saved(&self) -> bool {
        !matches!(self, Self::GeneratedFromVocabulary)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialConfig {
    pub vocabulary: Option<VocabularySource>,
    pub sentences: Option<SentenceSource>,
}

impl MaterialConfig {
    pub fn from_draft(draft: &PracticeDraft) -> Self {
        let accepts_sentences = DEFINITIONS.iter().any(|definition| {
            draft.exercise_ids.contains(definition.id())
                && definition.material.accepts_saved_sentences()
        });
        Self {
            vocabulary: Some(draft.vocabulary.clone()),
            sentences: accepts_sentences.then(|| draft.sentence_source.clone()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExerciseMaterialPlan {
    pub exercise_id: &'static str,
    pub preparation: PreparationKind,
    pub preparation_services: &'static [ExternalService],
    pub assessment_authority: VerdictAuthority,
    pub requires_grammar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialPlan {
    pub vocabulary: Option<VocabularySource>,
    pub sentences: Option<SentenceSource>,
    pub exercises: Vec<ExerciseMaterialPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaterialPlanError {
    NoExercises,
    UnknownExercise(String),
    MissingVocabulary(&'static str),
    MissingSentenceSource(&'static str),
}

impl ExerciseMaterialPlan {
    fn new(definition: &ExerciseDefinition, preparation: PreparationKind) -> Self {
        Self {
            exercise_id: definition.id(),
            preparation,
            preparation_services: preparation.preparation_services(definition.external_services),
            assessment_authority: definition.verdict_authority,
            requires_grammar: definition.material.requires_grammar(),
        }
    }

    pub fn for_saved_session(
        exercise_id: &str,
        has_sentence_snapshot: bool,
    ) -> Result<Self, MaterialPlanError> {
        let definition = definition(exercise_id)
            .ok_or_else(|| MaterialPlanError::UnknownExercise(exercise_id.to_owned()))?;
        let preparation = if has_sentence_snapshot {
            definition
                .material
                .saved_preparation()
                .unwrap_or(PreparationKind::Vocabulary)
        } else {
            PreparationKind::Vocabulary
        };
        Ok(Self::new(definition, preparation))
    }

    pub fn requires_text_ai(&self) -> bool {
        self.preparation_services.contains(&ExternalService::AiText)
            || self.assessment_authority == VerdictAuthority::TranslationEvaluator
    }
}

impl MaterialPlan {
    pub fn build(
        exercise_ids: &BTreeSet<String>,
        config: &MaterialConfig,
    ) -> Result<Self, MaterialPlanError> {
        if exercise_ids.is_empty() {
            return Err(MaterialPlanError::NoExercises);
        }
        for id in exercise_ids {
            if definition(id).is_none() {
                return Err(MaterialPlanError::UnknownExercise(id.clone()));
            }
        }
        let mut needs_vocabulary = false;
        let mut needs_sentences = false;
        let mut exercises = Vec::new();
        for definition in DEFINITIONS
            .iter()
            .filter(|entry| exercise_ids.contains(entry.id()))
        {
            let preparation = if let Some(saved) = definition.material.saved_preparation() {
                needs_sentences = true;
                match config.sentences.as_ref() {
                    Some(SentenceSource::GeneratedFromVocabulary) => PreparationKind::Vocabulary,
                    Some(SentenceSource::PersonalSet(_) | SentenceSource::AllSaved) => saved,
                    None => return Err(MaterialPlanError::MissingSentenceSource(definition.id())),
                }
            } else {
                PreparationKind::Vocabulary
            };
            if preparation == PreparationKind::Vocabulary {
                if config.vocabulary.is_none() {
                    return Err(MaterialPlanError::MissingVocabulary(definition.id()));
                }
                needs_vocabulary = true;
            }
            exercises.push(ExerciseMaterialPlan::new(definition, preparation));
        }
        Ok(Self {
            vocabulary: if needs_vocabulary {
                config.vocabulary.clone()
            } else {
                None
            },
            sentences: if needs_sentences {
                config.sentences.clone()
            } else {
                None
            },
            exercises,
        })
    }

    pub fn requires_preparation_service(&self, service: ExternalService) -> bool {
        self.exercises
            .iter()
            .any(|entry| entry.preparation_services.contains(&service))
    }

    pub fn requires_text_ai(&self) -> bool {
        self.exercises
            .iter()
            .any(ExerciseMaterialPlan::requires_text_ai)
    }

    pub fn from_draft(draft: &PracticeDraft) -> Result<Self, MaterialPlanError> {
        Self::build(&draft.exercise_ids, &MaterialConfig::from_draft(draft))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::practice_draft::DictionaryFilters;

    fn selection(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn saved_translation_does_not_require_lexical_source_or_ai_preparation() {
        let config = MaterialConfig {
            vocabulary: None,
            sentences: Some(SentenceSource::AllSaved),
        };
        let plan = MaterialPlan::build(&selection(&["sentence-translation"]), &config).unwrap();
        assert_eq!(plan.vocabulary, None);
        assert_eq!(
            plan.exercises[0].preparation,
            PreparationKind::SavedTranslation
        );
        assert!(plan.exercises[0].preparation_services.is_empty());
        assert_eq!(
            plan.exercises[0].assessment_authority,
            VerdictAuthority::TranslationEvaluator
        );
    }

    #[test]
    fn mixed_session_requires_words_and_saved_sentences() {
        let mut config = MaterialConfig {
            vocabulary: None,
            sentences: Some(SentenceSource::AllSaved),
        };
        let ids = selection(&["matching", "sentence-transformation"]);
        assert_eq!(
            MaterialPlan::build(&ids, &config),
            Err(MaterialPlanError::MissingVocabulary("matching"))
        );
        config.vocabulary = Some(VocabularySource::Dictionary(DictionaryFilters::default()));
        let plan = MaterialPlan::build(&ids, &config).unwrap();
        assert_eq!(plan.vocabulary, config.vocabulary);
        assert_eq!(plan.sentences, config.sentences);
        let transformation = plan
            .exercises
            .iter()
            .find(|entry| entry.exercise_id == "sentence-transformation")
            .unwrap();
        assert!(transformation.requires_grammar);
        assert_eq!(
            transformation.preparation_services,
            &[ExternalService::AiText]
        );
    }

    #[test]
    fn legacy_configuration_retains_existing_preparation_requirements() {
        let mut draft = PracticeDraft::default();
        draft.exercise_ids = selection(&["matching", "sentence-translation"]);
        let plan = MaterialPlan::from_draft(&draft).unwrap();
        assert_eq!(plan.vocabulary, Some(draft.vocabulary));
        assert_eq!(
            plan.sentences,
            Some(SentenceSource::GeneratedFromVocabulary)
        );
        assert!(
            plan.exercises
                .iter()
                .all(|entry| entry.preparation == PreparationKind::Vocabulary)
        );
    }

    #[test]
    fn saved_sentence_draft_does_not_require_dictionary_filters() {
        let mut draft = PracticeDraft::default();
        draft.exercise_ids = selection(&["sentence-translation"]);
        draft.vocabulary = VocabularySource::Dictionary(DictionaryFilters {
            hsk: Default::default(),
            categories: Default::default(),
            parts_of_speech: Default::default(),
        });
        draft.sentence_source = SentenceSource::AllSaved;
        assert!(draft.validate().is_ok());
        assert!(!draft.requires_vocabulary());
        assert!(MaterialPlan::from_draft(&draft).unwrap().requires_text_ai());
        draft.exercise_ids.insert("matching".to_owned());
        assert!(draft.requires_vocabulary());
        assert!(draft.validate().is_err());
        draft.exercise_ids.remove("matching");
        draft.sentence_source = SentenceSource::GeneratedFromVocabulary;
        assert!(draft.requires_vocabulary());
        assert!(draft.validate().is_err());
    }

    #[test]
    fn replay_uses_the_same_material_requirements_as_launch() {
        for source in [
            SentenceSource::GeneratedFromVocabulary,
            SentenceSource::AllSaved,
        ] {
            let mut draft = PracticeDraft::default();
            draft.exercise_ids = selection(&["matching", "sentence-translation"]);
            draft.sentence_source = source;
            let plan = MaterialPlan::from_draft(&draft).unwrap();
            for entry in plan.exercises {
                let replay = ExerciseMaterialPlan::for_saved_session(
                    entry.exercise_id,
                    draft.sentence_source.is_saved(),
                )
                .unwrap();
                assert_eq!(entry, replay);
            }
        }
    }

    #[test]
    fn irrelevant_sources_are_not_part_of_plan() {
        let config = MaterialConfig {
            vocabulary: Some(VocabularySource::Dictionary(DictionaryFilters::default())),
            sentences: Some(SentenceSource::AllSaved),
        };
        let plan = MaterialPlan::build(&selection(&["matching"]), &config).unwrap();
        assert_eq!(plan.sentences, None);
    }
}
