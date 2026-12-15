mod configuration;
mod sql;
pub use configuration::*;
pub use sql::*;

use serde::{Deserialize, Serialize};
use serde::de::Error as _;
use zipeek_plugin_core::{ExercisePluginAvailability, PluginRegistry};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExercisePreparationRecord {
    pub kind: String,
    pub is_default: bool,
    pub required_services: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseRoleRecord {
    pub role: String,
    pub kind: String,
    pub ordinal: u32,
    pub optional: bool,
    pub repeated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseInteractionRecord {
    pub role: String,
    pub kind: String,
    pub response_role: String,
    pub ordinal: u32,
    pub alternative_group: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseVariantStimulusRecord {
    pub role: String,
    pub modality: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseVariantRecord {
    pub code: String,
    pub ordinal: u32,
    pub stimuli: Vec<ExerciseVariantStimulusRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseDefinitionRecord {
    pub exercise_code: String,
    pub implementation_code: String,
    pub implementation_version: u32,
    pub implementation_plugin: Option<String>,
    pub category: String,
    pub category_title: String,
    pub category_order: u32,
    pub material_capability: String,
    pub verdict_authority: String,
    pub title: String,
    pub presentation_description: String,
    pub icon_code: String,
    pub configuration_tab: String,
    pub quick: bool,
    pub configuration_order: u32,
    pub playlist_order: u32,
    pub description: String,
    pub visible_input_contract: String,
    pub learner_output_contract: String,
    pub enabled: bool,
    pub stimuli: Vec<ExerciseRoleRecord>,
    pub presentations: Vec<ExerciseRoleRecord>,
    pub responses: Vec<ExerciseRoleRecord>,
    pub interactions: Vec<ExerciseInteractionRecord>,
    pub capabilities: Vec<String>,
    pub feedback: Vec<String>,
    pub assessment_services: Vec<String>,
    pub variants: Vec<ExerciseVariantRecord>,
    pub mechanics: Vec<String>,
    pub session_hosts: Vec<String>,
    pub preparations: Vec<ExercisePreparationRecord>,
    pub configuration: ExerciseConfigurationRecord,
}

impl ExerciseDefinitionRecord {
    pub fn plugin_availability(&self, registry: &PluginRegistry) -> ExercisePluginAvailability {
        registry.exercise_availability(
            self.enabled,
            self.implementation_plugin.as_deref(),
            &self.implementation_code,
            self.implementation_version,
        )
    }
}

#[derive(Debug, Deserialize)]
pub struct ExerciseCataloguePayload {
    payload: String,
}

pub fn decode_exercise_catalogue(
    rows: Vec<ExerciseCataloguePayload>,
) -> Result<Vec<ExerciseDefinitionRecord>, serde_json::Error> {
    rows.into_iter()
        .map(|row| {
            let record: ExerciseDefinitionRecord = serde_json::from_str(&row.payload)?;
            record.configuration.validate().map_err(serde_json::Error::custom)?;
            for option in &record.configuration.options {
                if option.variant_code.as_ref().is_some_and(|code| {
                    !record.variants.iter().any(|variant| variant.code == *code)
                }) {
                    return Err(serde_json::Error::custom("configuration option references an unknown variant"));
                }
            }
            Ok(record)
        })
        .collect()
}
