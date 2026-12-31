use std::collections::{BTreeMap, BTreeSet};

use crate::speech::SpeechRequirements;
use thiserror::Error;
use zipeek_core::practice::ExerciseVariant;
use zipeek_db::practice::ExerciseDefinitionRecord;
use zipeek_exercises::definition::definition;
use zipeek_exercises::material::*;
use zipeek_exercises::practice_draft::*;

use super::super::ExerciseConfiguration;
use super::PracticeSession;

#[derive(Debug, Error)]
pub enum CatalogueRequirementsError {
    #[error("Unsupported material plan: {0:?}")]
    MaterialPlan(MaterialPlanError),
    #[error("Exercise {0} is missing or disabled in the dictionary catalogue")]
    MissingExercise(String),
    #[error("Exercise {exercise} has an unsupported {field}: {value}")]
    Unsupported {
        exercise: String,
        field: &'static str,
        value: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum GraphicMaterialCapability {
    CharacterComponents,
    StrokeGeometry,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionRequirements {
    pub text_ai: bool,
    pub speech: SpeechRequirements,
    pub image_generation: bool,
    graphics: BTreeMap<&'static str, BTreeSet<GraphicMaterialCapability>>,
}

impl SessionRequirements {
    pub fn graphics(&self) -> &BTreeMap<&'static str, BTreeSet<GraphicMaterialCapability>> {
        &self.graphics
    }

    pub fn for_draft(
        draft: &PracticeDraft,
        catalogue: &[ExerciseDefinitionRecord],
    ) -> Result<Self, CatalogueRequirementsError> {
        let plan =
            MaterialPlan::from_draft(draft).map_err(CatalogueRequirementsError::MaterialPlan)?;
        Self::for_launch(draft, &plan, catalogue)
    }

    pub(super) fn for_launch(
        draft: &PracticeDraft,
        plan: &MaterialPlan,
        catalogue: &[ExerciseDefinitionRecord],
    ) -> Result<Self, CatalogueRequirementsError> {
        let mut requirements = Self::default();
        let host = if matches!(draft.length, SessionLength::Endless) {
            "endless"
        } else {
            "fixed"
        };
        for exercise in &plan.exercises {
            requirements.include_material(exercise, catalogue, host)?;
        }
        for variant in draft.active_formats() {
            requirements.include_variant(variant, catalogue)?;
        }
        Ok(requirements)
    }

    pub fn for_saved_session(
        saved: &PracticeSession,
        catalogue: &[ExerciseDefinitionRecord],
    ) -> Result<Self, CatalogueRequirementsError> {
        let mut requirements = Self::default();
        let host = if saved.session_mode.is_endless() {
            "endless"
        } else {
            "fixed"
        };
        for (id, configuration) in &saved.exercise_configurations {
            let plan = ExerciseMaterialPlan::for_session_material(
                id,
                saved.sentences.is_some(),
                saved.builder_sentences.is_some(),
                &saved.material,
            )
            .map_err(CatalogueRequirementsError::MaterialPlan)?;
            requirements.include_material(&plan, catalogue, host)?;
            let formats = match configuration {
                ExerciseConfiguration::Matching(options) => &options.formats,
                ExerciseConfiguration::MultipleChoice(options) => &options.formats,
                _ => continue,
            };
            for token in formats {
                let variant = ExerciseVariant::from_seed_token(token).ok_or_else(|| {
                    CatalogueRequirementsError::Unsupported {
                        exercise: id.clone(),
                        field: "variant",
                        value: token.clone(),
                    }
                })?;
                requirements.include_variant(variant, catalogue)?;
            }
        }
        Ok(requirements)
    }

    fn record<'a>(
        catalogue: &'a [ExerciseDefinitionRecord],
        code: &str,
    ) -> Result<&'a ExerciseDefinitionRecord, CatalogueRequirementsError> {
        catalogue
            .iter()
            .find(|record| record.exercise_code == code && record.enabled)
            .ok_or_else(|| CatalogueRequirementsError::MissingExercise(code.to_owned()))
    }

    fn include_material(
        &mut self,
        plan: &ExerciseMaterialPlan,
        catalogue: &[ExerciseDefinitionRecord],
        host: &str,
    ) -> Result<(), CatalogueRequirementsError> {
        if cfg!(debug_assertions) && plan.exercise_id == "test-exercise" {
            return Ok(());
        }
        let record = Self::record(catalogue, plan.exercise_id)?;
        let unsupported =
            |field: &'static str, value: &str| CatalogueRequirementsError::Unsupported {
                exercise: plan.exercise_id.to_owned(),
                field,
                value: value.to_owned(),
            };
        let compiled = definition(plan.exercise_id).ok_or_else(|| {
            CatalogueRequirementsError::MissingExercise(plan.exercise_id.to_owned())
        })?;
        if record.material_capability != compiled.material.code() {
            return Err(unsupported(
                "material capability",
                &record.material_capability,
            ));
        }
        if record.verdict_authority != plan.assessment_authority.code() {
            return Err(unsupported("verdict authority", &record.verdict_authority));
        }
        if !record.session_hosts.iter().any(|value| value == host) {
            return Err(unsupported("session host", host));
        }
        let kind = plan.preparation.code();
        let preparation = record
            .preparations
            .iter()
            .find(|value| value.kind == kind)
            .ok_or_else(|| unsupported("preparation", kind))?;
        for service in preparation
            .required_services
            .iter()
            .chain(&record.assessment_services)
        {
            match service.as_str() {
                "ai_text" => self.text_ai = true,
                "image_generation" => self.image_generation = true,
                _ => return Err(unsupported("external service", service)),
            }
        }
        if plan.exercise_id == "speaking" {
            self.speech.assessment = true;
        }
        let mut graphics = BTreeSet::new();
        for capability in &record.capabilities {
            match capability.as_str() {
                "character_components" => {
                    graphics.insert(GraphicMaterialCapability::CharacterComponents);
                }
                "stroke_geometry" => {
                    graphics.insert(GraphicMaterialCapability::StrokeGeometry);
                }
                "audio_playback" => self.speech.playback = true,
                "local_speech_reference" => self.speech.waveform = true,
                "microphone" => self.speech.recording = true,
                "lexical_content"
                | "authored_questions"
                | "sentence_content"
                | "narrative_content"
                | "grammar_construction"
                | "image_display" => {}
                _ => return Err(unsupported("capability", capability)),
            }
        }
        if !graphics.is_empty() {
            if plan.preparation != PreparationKind::Vocabulary {
                return Err(unsupported("graphic material preparation", kind));
            }
            self.graphics.insert(plan.exercise_id, graphics);
        }
        Ok(())
    }

    fn include_variant(
        &mut self,
        variant: ExerciseVariant,
        catalogue: &[ExerciseDefinitionRecord],
    ) -> Result<(), CatalogueRequirementsError> {
        let code = if variant.is_mcq() {
            "multiple-choice"
        } else {
            "matching"
        };
        let record = Self::record(catalogue, code)?;
        let selected = record
            .variants
            .iter()
            .find(|value| value.code == variant.seed_token())
            .ok_or_else(|| CatalogueRequirementsError::Unsupported {
                exercise: code.to_owned(),
                field: "variant",
                value: variant.seed_token().to_owned(),
            })?;
        let audio = selected
            .stimuli
            .iter()
            .any(|value| value.modality == "audio");
        let image = selected
            .stimuli
            .iter()
            .any(|value| value.modality == "image");
        if audio != variant.needs_audio() || image != variant.needs_image() {
            return Err(CatalogueRequirementsError::Unsupported {
                exercise: code.to_owned(),
                field: "variant modalities",
                value: variant.seed_token().to_owned(),
            });
        }
        self.speech.waveform |= audio;
        self.image_generation |= image;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_db::practice::*;

    fn record(code: &str) -> ExerciseDefinitionRecord {
        let compiled = definition(code).unwrap();
        ExerciseDefinitionRecord {
            exercise_code: code.into(),
            implementation_code: code.into(),
            implementation_version: compiled.version,
            implementation_plugin: None,
            category: String::new(),
            category_title: String::new(),
            category_order: 0,
            material_capability: compiled.material.code().into(),
            verdict_authority: compiled.verdict_authority.code().into(),
            title: String::new(),
            presentation_description: String::new(),
            icon_code: String::new(),
            configuration_tab: String::new(),
            quick: false,
            configuration_order: 0,
            playlist_order: 0,
            description: String::new(),
            visible_input_contract: String::new(),
            learner_output_contract: String::new(),
            enabled: true,
            stimuli: vec![],
            presentations: vec![],
            responses: vec![],
            interactions: vec![],
            capabilities: vec![],
            feedback: vec![],
            assessment_services: vec![],
            variants: vec![],
            mechanics: vec![],
            session_hosts: vec!["fixed".into()],
            preparations: vec![ExercisePreparationRecord {
                kind: compiled.material.default_preparation().code().into(),
                is_default: true,
                required_services: vec![],
            }],
            configuration: ExerciseConfigurationRecord {
                groups: vec![],
                bindings: vec![],
                options: vec![],
                exclusions: vec![],
                visibility: vec![],
                presets: vec![],
                preset_values: vec![],
            },
        }
    }

    #[test]
    fn selected_preparation_and_assessment_determine_services() {
        let mut record = record("sentence-translation");
        record.preparations[0].required_services = vec!["ai_text".into()];
        record.preparations.push(ExercisePreparationRecord {
            kind: "saved_translation".into(),
            is_default: false,
            required_services: vec![],
        });
        let plan =
            ExerciseMaterialPlan::for_saved_session("sentence-translation", true, false).unwrap();
        let mut requirements = SessionRequirements::default();
        requirements
            .include_material(&plan, &[record.clone()], "fixed")
            .unwrap();
        assert!(!requirements.text_ai);
        record.assessment_services.push("ai_text".into());
        requirements
            .include_material(&plan, &[record.clone()], "fixed")
            .unwrap();
        assert!(requirements.text_ai);
        record.preparations.pop();
        assert!(
            requirements
                .include_material(&plan, &[record], "fixed")
                .is_err()
        );
    }

    #[test]
    fn graphic_and_external_requirements_come_from_catalogue() {
        let mut record = record("write-hanzi");
        record.capabilities.push("stroke_geometry".into());
        let plan = ExerciseMaterialPlan::for_saved_session("write-hanzi", false, false).unwrap();
        let mut requirements = SessionRequirements::default();
        requirements
            .include_material(&plan, &[record.clone()], "fixed")
            .unwrap();
        assert!(
            requirements.graphics()["write-hanzi"]
                .contains(&GraphicMaterialCapability::StrokeGeometry)
        );
        record.preparations[0]
            .required_services
            .push("unknown_service".into());
        assert!(
            requirements
                .include_material(&plan, &[record], "fixed")
                .is_err()
        );
    }

    #[test]
    fn speaking_endless_requires_local_reference_and_microphone() {
        let mut record = record("speaking");
        record.session_hosts.push("endless".into());
        record.capabilities = vec![
            "lexical_content".into(),
            "microphone".into(),
            "local_speech_reference".into(),
        ];
        let plan = ExerciseMaterialPlan::for_saved_session("speaking", false, false).unwrap();
        let mut requirements = SessionRequirements::default();
        requirements
            .include_material(&plan, &[record], "endless")
            .unwrap();
        assert!(requirements.speech.waveform);
        assert!(requirements.speech.recording);
        assert!(!requirements.text_ai);
    }

    #[test]
    fn audio_variant_requires_waveform_and_rejects_inconsistent_modalities() {
        let mut record = record("matching");
        let variant = ExerciseVariant::MatchingAudioHanzi;
        record.variants.push(ExerciseVariantRecord {
            code: variant.seed_token().into(),
            ordinal: 1,
            stimuli: vec![ExerciseVariantStimulusRecord {
                role: "left_tiles".into(),
                modality: "audio".into(),
            }],
        });
        let mut requirements = SessionRequirements::default();
        requirements
            .include_variant(variant, &[record.clone()])
            .unwrap();
        assert!(requirements.speech.waveform);
        assert!(!requirements.speech.recording);
        record.variants[0].stimuli[0].modality = "hanzi".into();
        assert!(requirements.include_variant(variant, &[record]).is_err());
    }
}
