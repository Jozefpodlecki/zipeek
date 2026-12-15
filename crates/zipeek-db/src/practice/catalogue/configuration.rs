use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExerciseParameterKind {
    Boolean,
    Integer,
    Choice,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExerciseParameterValue {
    Boolean(bool),
    Integer(i32),
    Choice(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseParameterGroupRecord {
    pub code: String,
    pub title: String,
    pub ordinal: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseParameterBindingRecord {
    pub code: String,
    pub title: String,
    pub description: Option<String>,
    pub kind: ExerciseParameterKind,
    pub group_code: String,
    pub ordinal: u32,
    pub min_count: u8,
    pub max_count: u8,
    pub execution_path: String,
    pub is_collection: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseParameterOptionRecord {
    pub parameter_code: String,
    pub option_code: String,
    pub title: String,
    pub description: Option<String>,
    pub ordinal: u32,
    pub boolean_value: Option<bool>,
    pub integer_value: Option<i32>,
    pub text_value: Option<String>,
    pub variant_code: Option<String>,
    pub is_default: bool,
}

impl ExerciseParameterOptionRecord {
    pub fn value(&self, kind: ExerciseParameterKind) -> Option<ExerciseParameterValue> {
        match (kind, self.boolean_value, self.integer_value, self.text_value.as_ref()) {
            (ExerciseParameterKind::Boolean, Some(value), None, None) => {
                Some(ExerciseParameterValue::Boolean(value))
            }
            (ExerciseParameterKind::Integer, None, Some(value), None) => {
                Some(ExerciseParameterValue::Integer(value))
            }
            (ExerciseParameterKind::Choice, None, None, Some(value)) => {
                Some(ExerciseParameterValue::Choice(value.clone()))
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseParameterExclusionRecord {
    pub parameter_code: String,
    pub option_code: String,
    pub other_parameter_code: String,
    pub other_option_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseParameterVisibilityRecord {
    pub parameter_code: String,
    pub controller_code: String,
    pub controller_option_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExercisePresetRecord {
    pub code: String,
    pub title: String,
    pub ordinal: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExercisePresetValueRecord {
    pub preset_code: String,
    pub parameter_code: String,
    pub option_code: String,
    pub ordinal: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExerciseConfigurationRecord {
    pub groups: Vec<ExerciseParameterGroupRecord>,
    pub bindings: Vec<ExerciseParameterBindingRecord>,
    pub options: Vec<ExerciseParameterOptionRecord>,
    pub exclusions: Vec<ExerciseParameterExclusionRecord>,
    pub visibility: Vec<ExerciseParameterVisibilityRecord>,
    pub presets: Vec<ExercisePresetRecord>,
    pub preset_values: Vec<ExercisePresetValueRecord>,
}

pub type ExerciseParameterOverrides = BTreeMap<String, Vec<String>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedExerciseValue {
    Scalar(ExerciseParameterValue),
    Collection(Vec<ExerciseParameterValue>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedExerciseParameter {
    pub execution_path: String,
    pub value: ResolvedExerciseValue,
    pub selected_options: Vec<String>,
}

pub type ResolvedExerciseConfiguration = BTreeMap<String, ResolvedExerciseParameter>;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExerciseParameterError {
    #[error("invalid configuration catalogue: {0}")]
    InvalidCatalogue(String),
    #[error("unknown exercise preset: {0}")]
    UnknownPreset(String),
    #[error("unknown exercise parameter: {0}")]
    UnknownParameter(String),
    #[error("invalid selection for exercise parameter: {0}")]
    InvalidSelection(String),
    #[error("incompatible exercise parameters: {0}, {1}")]
    ExcludedCombination(String, String),
}

impl ExerciseConfigurationRecord {
    pub fn options_for(&self, parameter_code: &str) -> Vec<&ExerciseParameterOptionRecord> {
        let mut options: Vec<_> = self.options.iter().filter(|option| option.parameter_code == parameter_code).collect();
        options.sort_unstable_by_key(|option| option.ordinal);
        options
    }

    pub fn validate(&self) -> Result<(), ExerciseParameterError> {
        let mut groups = BTreeSet::new();
        let mut group_ordinals = BTreeSet::new();
        for group in &self.groups {
            if group.code.is_empty() || group.title.trim().is_empty()
                || !groups.insert(group.code.as_str()) || !group_ordinals.insert(group.ordinal)
            {
                return Err(ExerciseParameterError::InvalidCatalogue(group.code.clone()));
            }
        }
        let mut bindings = BTreeMap::new();
        let mut paths = BTreeSet::new();
        let mut ordinals = BTreeSet::new();
        for binding in &self.bindings {
            if binding.code.is_empty() || binding.title.trim().is_empty()
                || binding.execution_path.is_empty() || binding.min_count == 0
                || binding.max_count < binding.min_count
                || (!binding.is_collection && (binding.min_count != 1 || binding.max_count != 1))
                || !groups.contains(binding.group_code.as_str())
                || bindings.insert(binding.code.as_str(), binding).is_some()
                || !paths.insert(binding.execution_path.as_str())
                || !ordinals.insert((binding.group_code.as_str(), binding.ordinal))
            {
                return Err(ExerciseParameterError::InvalidCatalogue(binding.code.clone()));
            }
        }
        let mut options = BTreeSet::new();
        let mut values = BTreeSet::new();
        let mut option_ordinals = BTreeSet::new();
        for option in &self.options {
            let binding = bindings.get(option.parameter_code.as_str()).ok_or_else(|| {
                ExerciseParameterError::InvalidCatalogue(option.parameter_code.clone())
            })?;
            let value = option.value(binding.kind).ok_or_else(|| {
                ExerciseParameterError::InvalidCatalogue(option.parameter_code.clone())
            })?;
            if option.option_code.is_empty() || option.title.trim().is_empty()
                || option.variant_code.as_ref().is_some_and(|variant| {
                    option.text_value.as_ref() != Some(variant)
                })
                || !options.insert((option.parameter_code.as_str(), option.option_code.as_str()))
                || !values.insert((option.parameter_code.as_str(), value))
                || !option_ordinals.insert((option.parameter_code.as_str(), option.ordinal))
            {
                return Err(ExerciseParameterError::InvalidCatalogue(option.parameter_code.clone()));
            }
        }
        for binding in &self.bindings {
            let count = self.options.iter().filter(|option| option.parameter_code == binding.code).count();
            if count < usize::from(binding.max_count) {
                return Err(ExerciseParameterError::InvalidCatalogue(binding.code.clone()));
            }
        }
        for exclusion in &self.exclusions {
            if exclusion.parameter_code == exclusion.other_parameter_code
                || !options.contains(&(exclusion.parameter_code.as_str(), exclusion.option_code.as_str()))
                || !options.contains(&(exclusion.other_parameter_code.as_str(), exclusion.other_option_code.as_str()))
            {
                return Err(ExerciseParameterError::InvalidCatalogue(exclusion.parameter_code.clone()));
            }
        }
        for condition in &self.visibility {
            if condition.parameter_code == condition.controller_code
                || !bindings.contains_key(condition.parameter_code.as_str())
                || !options.contains(&(condition.controller_code.as_str(), condition.controller_option_code.as_str()))
            {
                return Err(ExerciseParameterError::InvalidCatalogue(condition.parameter_code.clone()));
            }
        }
        let mut presets = BTreeSet::new();
        let mut preset_ordinals = BTreeSet::new();
        for preset in &self.presets {
            if preset.code.is_empty() || preset.title.trim().is_empty()
                || !presets.insert(preset.code.as_str()) || !preset_ordinals.insert(preset.ordinal)
            {
                return Err(ExerciseParameterError::InvalidCatalogue(preset.code.clone()));
            }
        }
        let mut preset_values = BTreeSet::new();
        let mut preset_value_ordinals = BTreeSet::new();
        for value in &self.preset_values {
            if !presets.contains(value.preset_code.as_str())
                || !options.contains(&(value.parameter_code.as_str(), value.option_code.as_str()))
                || !preset_values.insert((value.preset_code.as_str(), value.parameter_code.as_str(), value.option_code.as_str()))
                || !preset_value_ordinals.insert((value.preset_code.as_str(), value.parameter_code.as_str(), value.ordinal))
            {
                return Err(ExerciseParameterError::InvalidCatalogue(value.preset_code.clone()));
            }
        }
        self.resolve_validated(None, &BTreeMap::new())?;
        for preset in &self.presets {
            self.resolve_validated(Some(&preset.code), &BTreeMap::new())?;
        }
        Ok(())
    }

    pub fn resolve(
        &self,
        preset: Option<&str>,
        overrides: &ExerciseParameterOverrides,
    ) -> Result<ResolvedExerciseConfiguration, ExerciseParameterError> {
        self.validate()?;
        self.resolve_validated(preset, overrides)
    }

    fn resolve_validated(
        &self,
        preset: Option<&str>,
        overrides: &ExerciseParameterOverrides,
    ) -> Result<ResolvedExerciseConfiguration, ExerciseParameterError> {
        let mut selected = BTreeMap::<String, Vec<String>>::new();
        if let Some(code) = preset {
            if !self.presets.iter().any(|value| value.code == code) {
                return Err(ExerciseParameterError::UnknownPreset(code.to_owned()));
            }
            let mut values: Vec<_> = self.preset_values.iter().filter(|value| value.preset_code == code).collect();
            values.sort_unstable_by_key(|value| value.ordinal);
            for value in values {
                selected.entry(value.parameter_code.clone()).or_default().push(value.option_code.clone());
            }
        }
        selected.extend(overrides.clone());
        for code in selected.keys() {
            if !self.bindings.iter().any(|binding| binding.code == *code) {
                return Err(ExerciseParameterError::UnknownParameter(code.clone()));
            }
        }
        let mut result = BTreeMap::new();
        for binding in &self.bindings {
            let options = self.options_for(&binding.code);
            let choices = selected.remove(&binding.code).unwrap_or_else(|| {
                options.iter().filter(|option| option.is_default).map(|option| option.option_code.clone()).collect()
            });
            let codes: BTreeSet<_> = choices.iter().map(String::as_str).collect();
            if choices.len() != codes.len()
                || choices.len() < usize::from(binding.min_count)
                || choices.len() > usize::from(binding.max_count)
            {
                return Err(ExerciseParameterError::InvalidSelection(binding.code.clone()));
            }
            let admitted = choices.iter().map(|code| {
                options.iter().copied().find(|option| option.option_code == *code)
                    .ok_or_else(|| ExerciseParameterError::InvalidSelection(binding.code.clone()))
            }).collect::<Result<Vec<_>, _>>()?;
            let values = admitted.iter().map(|option| {
                option.value(binding.kind).ok_or_else(|| ExerciseParameterError::InvalidCatalogue(binding.code.clone()))
            }).collect::<Result<Vec<_>, _>>()?;
            let value = if binding.is_collection {
                ResolvedExerciseValue::Collection(values)
            } else {
                ResolvedExerciseValue::Scalar(values.into_iter().next().ok_or_else(|| {
                    ExerciseParameterError::InvalidSelection(binding.code.clone())
                })?)
            };
            result.insert(binding.code.clone(), ResolvedExerciseParameter {
                execution_path: binding.execution_path.clone(),
                value,
                selected_options: admitted.iter().map(|option| option.option_code.clone()).collect(),
            });
        }
        for exclusion in &self.exclusions {
            if Self::has_option(&result, &exclusion.parameter_code, &exclusion.option_code)
                && Self::has_option(&result, &exclusion.other_parameter_code, &exclusion.other_option_code)
            {
                return Err(ExerciseParameterError::ExcludedCombination(
                    exclusion.parameter_code.clone(), exclusion.other_parameter_code.clone(),
                ));
            }
        }
        Ok(result)
    }

    pub fn is_visible(&self, code: &str, resolved: &ResolvedExerciseConfiguration) -> bool {
        resolved.contains_key(code) && self.visibility.iter()
            .filter(|condition| condition.parameter_code == code)
            .all(|condition| self.visibility.iter().any(|candidate| {
                candidate.parameter_code == code && candidate.controller_code == condition.controller_code
                    && Self::has_option(resolved, &candidate.controller_code, &candidate.controller_option_code)
            }))
    }

    fn has_option(resolved: &ResolvedExerciseConfiguration, code: &str, option: &str) -> bool {
        resolved.get(code).is_some_and(|parameter| parameter.selected_options.iter().any(|value| value == option))
    }
}
