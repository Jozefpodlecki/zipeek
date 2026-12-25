use std::collections::BTreeSet;

use serde_json::{Map, Value};
use thiserror::Error;
use zipeek_core::practice::ExerciseVariant;
use zipeek_db::practice::*;
use zipeek_exercises::definition::definition as compiled_definition;
use zipeek_exercises::local_quiz::ChoiceCounts;
use zipeek_exercises::translation::valid_translation_direction;

use super::ExerciseConfiguration;
use crate::practice::session::PracticeSession;

#[derive(Debug, Error)]
pub enum CatalogueConfigurationError {
    #[error(transparent)]
    Parameter(#[from] ExerciseParameterError),
    #[error("unsupported compiled exercise contract: {0}")]
    UnsupportedImplementation(String),
    #[error("invalid execution binding: {0}")]
    InvalidBinding(String),
    #[error("resolved exercise configuration is invalid for {0}")]
    InvalidConfiguration(String),
    #[error("exercise configuration serialization failed: {0}")]
    Serialization(#[from] serde_json::Error),
}

impl ExerciseConfiguration {
    pub fn from_catalogue(
        definition: &ExerciseDefinitionRecord,
        preset: Option<&str>,
        overrides: &ExerciseParameterOverrides,
    ) -> Result<Self, CatalogueConfigurationError> {
        let implementation = &definition.implementation_code;
        let compiled = compiled_definition(implementation).filter(|compiled| {
            definition.enabled
                && compiled.accepts_catalogue_contract(
                    &definition.exercise_code,
                    implementation,
                    definition.implementation_version,
                    definition.implementation_plugin.is_some(),
                )
        });
        if compiled.is_none() {
            return Err(CatalogueConfigurationError::UnsupportedImplementation(
                implementation.clone(),
            ));
        }
        let resolved = definition.configuration.resolve(preset, overrides)?;
        Self::apply_catalogue_parameters(implementation, &resolved)
    }

    pub fn catalogue_overrides(
        &self,
        definition: &ExerciseDefinitionRecord,
    ) -> Result<ExerciseParameterOverrides, CatalogueConfigurationError> {
        let implementation = &definition.implementation_code;
        if !definition.enabled
            || !self.valid_for_exercise(implementation)
            || !compiled_definition(implementation).is_some_and(|compiled| {
                compiled.accepts_catalogue_contract(
                    &definition.exercise_code,
                    implementation,
                    definition.implementation_version,
                    definition.implementation_plugin.is_some(),
                )
            })
        {
            return Err(CatalogueConfigurationError::InvalidConfiguration(
                implementation.clone(),
            ));
        }
        let encoded = serde_json::to_value(self)?;
        let settings = encoded
            .get("settings")
            .and_then(Value::as_object)
            .ok_or_else(|| {
                CatalogueConfigurationError::InvalidConfiguration(implementation.clone())
            })?;
        let expected = execution_paths(implementation, settings)?;
        let actual: BTreeSet<_> = definition
            .configuration
            .bindings
            .iter()
            .map(|binding| binding.execution_path.clone())
            .collect();
        if actual != expected || actual.len() != definition.configuration.bindings.len() {
            return Err(CatalogueConfigurationError::InvalidBinding(
                implementation.clone(),
            ));
        }
        let mut overrides = ExerciseParameterOverrides::new();
        for binding in &definition.configuration.bindings {
            let path = &binding.execution_path;
            let invalid = || CatalogueConfigurationError::InvalidBinding(path.clone());
            let values = if let Some((group, key)) = path.split_once('.') {
                let counts: ChoiceCounts = serde_json::from_value(
                    settings
                        .get(group)
                        .and_then(|value| value.get(key))
                        .ok_or_else(invalid)?
                        .clone(),
                )?;
                counts
                    .values()
                    .map(|count| ExerciseParameterValue::Integer(i32::from(count)))
                    .collect()
            } else {
                let value = settings.get(path).ok_or_else(invalid)?;
                if binding.is_collection {
                    serde_json::from_value::<Vec<ExerciseParameterValue>>(value.clone())?
                } else {
                    vec![serde_json::from_value(value.clone())?]
                }
            };
            let codes = values
                .iter()
                .map(|value| {
                    definition
                        .configuration
                        .options
                        .iter()
                        .find(|option| {
                            option.parameter_code == binding.code
                                && option.value(binding.kind).as_ref() == Some(value)
                        })
                        .map(|option| option.option_code.clone())
                        .ok_or_else(|| {
                            ExerciseParameterError::InvalidSelection(binding.code.clone())
                        })
                })
                .collect::<Result<Vec<_>, _>>()?;
            overrides.insert(binding.code.clone(), codes);
        }
        Ok(overrides)
    }

    pub fn validate_catalogue(
        &self,
        definition: &ExerciseDefinitionRecord,
    ) -> Result<(), CatalogueConfigurationError> {
        let overrides = self.catalogue_overrides(definition)?;
        Self::from_catalogue(definition, None, &overrides)?;
        Ok(())
    }

    fn apply_catalogue_parameters(
        implementation: &str,
        resolved: &ResolvedExerciseConfiguration,
    ) -> Result<Self, CatalogueConfigurationError> {
        let mut encoded = serde_json::to_value(Self::for_exercise(implementation))?;
        let settings = encoded
            .get_mut("settings")
            .and_then(Value::as_object_mut)
            .ok_or_else(|| {
                CatalogueConfigurationError::InvalidConfiguration(implementation.to_owned())
            })?;
        let expected = execution_paths(implementation, settings)?;
        let actual: BTreeSet<_> = resolved
            .values()
            .map(|parameter| parameter.execution_path.clone())
            .collect();
        if actual != expected || actual.len() != resolved.len() {
            return Err(CatalogueConfigurationError::InvalidBinding(format!(
                "{implementation}: missing, duplicate or unsupported execution fields"
            )));
        }
        for parameter in resolved.values() {
            let path = &parameter.execution_path;
            let invalid_binding = || CatalogueConfigurationError::InvalidBinding(path.clone());
            if let Some((group, key)) = path.split_once('.') {
                if implementation != "multiple-choice" || group != "counts" {
                    return Err(invalid_binding());
                }
                let ResolvedExerciseValue::Collection(values) = &parameter.value else {
                    return Err(invalid_binding());
                };
                let counts = values
                    .iter()
                    .map(|value| match value {
                        ExerciseParameterValue::Integer(count) => {
                            u8::try_from(*count).map_err(|_| invalid_binding())
                        }
                        _ => Err(invalid_binding()),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let counts = ChoiceCounts::from_values(counts).ok_or_else(invalid_binding)?;
                let field = settings
                    .get_mut(group)
                    .and_then(Value::as_object_mut)
                    .and_then(|fields| fields.get_mut(key))
                    .ok_or_else(invalid_binding)?;
                *field = serde_json::to_value(counts)?;
            } else {
                let field = settings.get_mut(path).ok_or_else(invalid_binding)?;
                let value = match &parameter.value {
                    ResolvedExerciseValue::Scalar(value) => serde_json::to_value(value)?,
                    ResolvedExerciseValue::Collection(values) => serde_json::to_value(values)?,
                };
                if !matches!(
                    (&*field, &value),
                    (Value::Bool(_), Value::Bool(_))
                        | (Value::Number(_), Value::Number(_))
                        | (Value::String(_), Value::String(_))
                        | (Value::Array(_), Value::Array(_))
                ) {
                    return Err(invalid_binding());
                }
                *field = value;
            }
        }
        let configuration: Self = serde_json::from_value(encoded)?;
        if !configuration.valid_for_exercise(implementation) {
            return Err(CatalogueConfigurationError::InvalidConfiguration(
                implementation.to_owned(),
            ));
        }
        Ok(configuration)
    }

    pub fn valid_for_exercise(&self, exercise_id: &str) -> bool {
        match (exercise_id, self) {
            #[cfg(debug_assertions)]
            ("test-exercise", Self::TestExercise(options)) => {
                (500..=60_000).contains(&options.duration_ms)
            }
            ("image-vocabulary", Self::ImageVocabulary(options)) => options.valid(),
            ("type", Self::TypeExercise(options)) => options.valid(),
            ("listening-choice", Self::ListeningChoice(_))
            | ("write-hanzi", Self::WriteHanzi(_))
            | ("character-builder", Self::CharacterBuilder(_))
            | ("sentence-builder", Self::SentenceBuilder(_))
            | ("sentence-transformation", Self::SentenceTransformation(_))
            | ("character-hunt", Self::CharacterHunt(_)) => true,
            ("matching", Self::Matching(options)) => {
                (2..=7).contains(&options.pair_count)
                    && !options.formats.is_empty()
                    && unique_formats(&options.formats)
                    && options.formats.iter().all(|format| {
                        ExerciseVariant::from_seed_token(format)
                            .is_some_and(|variant| !variant.is_mcq())
                    })
            }
            ("multiple-choice", Self::MultipleChoice(options)) => {
                options.counts.valid()
                    && !options.formats.is_empty()
                    && unique_formats(&options.formats)
                    && options.formats.iter().all(|format| {
                        ExerciseVariant::from_seed_token(format)
                            .is_some_and(|variant| variant.is_mcq())
                    })
            }
            ("story-builder", Self::StoryBuilder(options)) => options.0.validate().is_ok(),
            ("reading-comprehension", Self::ReadingComprehension(options)) => {
                options.0.validate().is_ok()
            }
            ("dialogue-response", Self::DialogueResponse(options))
            | ("conversation-practice", Self::ConversationPractice(options)) => {
                options.0.validate().is_ok()
            }
            ("phrase-builder", Self::PhraseBuilder(options)) => options.valid(),
            ("sentence-translation", Self::SentenceTranslation(options)) => {
                valid_translation_direction(&options.direction)
            }
            ("build-hanzi", Self::BuildHanzi(options)) => options.valid(),
            ("word-mosaics", Self::WordMosaics(options)) => options.0.valid(),
            ("speaking", Self::Speaking(options)) => options.0.valid(),
            ("fill-blank", Self::FillBlank(options)) => options.0.valid(),
            ("audio-dictation", Self::AudioDictation(options)) => options.0.valid(),
            ("spot-mistake", Self::SpotMistake(options)) => options.0.valid(),
            _ => false,
        }
    }
}

fn unique_formats(formats: &[String]) -> bool {
    let mut seen = BTreeSet::new();
    formats.iter().all(|format| seen.insert(format))
}

impl PracticeSession {
    pub fn validate_catalogue_configurations(
        &self,
        definitions: &[ExerciseDefinitionRecord],
    ) -> Result<(), CatalogueConfigurationError> {
        for (code, configuration) in &self.exercise_configurations {
            if cfg!(debug_assertions) && code == "test-exercise" {
                continue;
            }
            let definition = definitions
                .iter()
                .find(|definition| definition.exercise_code == *code)
                .ok_or_else(|| {
                    CatalogueConfigurationError::UnsupportedImplementation(code.clone())
                })?;
            configuration.validate_catalogue(definition)?;
        }
        Ok(())
    }
}

fn execution_paths(
    implementation: &str,
    settings: &Map<String, Value>,
) -> Result<BTreeSet<String>, CatalogueConfigurationError> {
    let relevant: &[&str] = match implementation {
        "story-builder" => &["passage_sentences", "story_gaps", "story_pinyin"],
        "reading-comprehension" => &["passage_sentences", "reading_pinyin"],
        "conversation-practice" => &["dialogue_turns", "conversation_pinyin"],
        "dialogue-response" => &["chat_choices", "conversation_pinyin"],
        "fill-blank" => &["cloze_meaning", "cloze_grammar", "cloze_mode"],
        "spot-mistake" => &["mistake_meaning", "mistake_mode"],
        "audio-dictation" => &["dictation_replays", "dictation_strict"],
        "speaking" => &["speaking_pinyin", "speaking_meaning"],
        _ => &[],
    };
    if !relevant.is_empty() {
        if relevant.iter().any(|key| !settings.contains_key(*key)) {
            return Err(CatalogueConfigurationError::InvalidConfiguration(
                implementation.to_owned(),
            ));
        }
        return Ok(relevant.iter().map(|key| (*key).to_owned()).collect());
    }
    let mut paths = BTreeSet::new();
    for (key, value) in settings {
        if implementation == "multiple-choice" && key == "counts" {
            let counts = value.as_object().ok_or_else(|| {
                CatalogueConfigurationError::InvalidConfiguration(implementation.to_owned())
            })?;
            paths.extend(counts.keys().map(|name| format!("counts.{name}")));
        } else {
            paths.insert(key.clone());
        }
    }
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use zipeek_exercises::definition::*;

    fn parameter(path: &str, value: ResolvedExerciseValue) -> ResolvedExerciseParameter {
        ResolvedExerciseParameter {
            execution_path: path.to_owned(),
            value,
            selected_options: Vec::new(),
        }
    }

    fn defaults(implementation: &str) -> ResolvedExerciseConfiguration {
        let encoded =
            serde_json::to_value(ExerciseConfiguration::for_exercise(implementation)).unwrap();
        let settings = encoded["settings"].as_object().unwrap();
        execution_paths(implementation, settings)
            .unwrap()
            .into_iter()
            .map(|path| {
                let value = if let Some((group, key)) = path.split_once('.') {
                    let counts: ChoiceCounts = serde_json::from_value(
                        settings
                            .get(group)
                            .and_then(|value| value.get(key))
                            .unwrap()
                            .clone(),
                    )
                    .unwrap();
                    ResolvedExerciseValue::Collection(
                        counts
                            .values()
                            .map(|count| ExerciseParameterValue::Integer(i32::from(count)))
                            .collect(),
                    )
                } else if let Some(values) = settings.get(path.as_str()).and_then(Value::as_array) {
                    ResolvedExerciseValue::Collection(
                        values
                            .iter()
                            .map(|value| serde_json::from_value(value.clone()).unwrap())
                            .collect(),
                    )
                } else {
                    ResolvedExerciseValue::Scalar(
                        serde_json::from_value(settings.get(path.as_str()).unwrap().clone())
                            .unwrap(),
                    )
                };
                (path.clone(), parameter(&path, value))
            })
            .collect()
    }

    #[test]
    fn typed_defaults_round_trip_through_catalogue_option_codes() {
        for compiled in DEFINITIONS
            .iter()
            .filter(|definition| definition.identity != ExerciseId::TestExercise)
        {
            let id = compiled.id();
            let mut bindings = Vec::new();
            let mut options = Vec::new();
            for (ordinal, (path, parameter)) in defaults(id).into_iter().enumerate() {
                let (is_collection, values) = match parameter.value {
                    ResolvedExerciseValue::Scalar(value) => (false, vec![value]),
                    ResolvedExerciseValue::Collection(values) => (true, values),
                };
                let kind = match &values[0] {
                    ExerciseParameterValue::Boolean(_) => ExerciseParameterKind::Boolean,
                    ExerciseParameterValue::Integer(_) => ExerciseParameterKind::Integer,
                    ExerciseParameterValue::Choice(_) => ExerciseParameterKind::Choice,
                };
                bindings.push(ExerciseParameterBindingRecord {
                    code: path.clone(),
                    title: path.clone(),
                    description: None,
                    kind,
                    group_code: "settings".into(),
                    ordinal: ordinal as u32,
                    min_count: 1,
                    max_count: values.len() as u8,
                    execution_path: path.clone(),
                    is_collection,
                });
                for (ordinal, value) in values.into_iter().enumerate() {
                    let (boolean_value, integer_value, text_value) = match value {
                        ExerciseParameterValue::Boolean(value) => (Some(value), None, None),
                        ExerciseParameterValue::Integer(value) => (None, Some(value), None),
                        ExerciseParameterValue::Choice(value) => (None, None, Some(value)),
                    };
                    options.push(ExerciseParameterOptionRecord {
                        parameter_code: path.clone(),
                        option_code: format!("option-{ordinal}"),
                        title: format!("Option {ordinal}"),
                        description: None,
                        ordinal: ordinal as u32,
                        boolean_value,
                        integer_value,
                        text_value,
                        variant_code: None,
                        is_default: true,
                    });
                }
            }
            {
                let alternatives = options
                    .iter()
                    .filter_map(|option| {
                        let value = option.boolean_value?;
                        let mut alternative = option.clone();
                        alternative.option_code = "alternative".into();
                        alternative.ordinal = 1;
                        alternative.boolean_value = Some(!value);
                        alternative.is_default = false;
                        Some(alternative)
                    })
                    .collect::<Vec<_>>();
                options.extend(alternatives);
            }
            let definition = ExerciseDefinitionRecord {
                exercise_code: id.into(),
                implementation_code: id.into(),
                implementation_version: compiled.version,
                implementation_plugin: matches!(id, "write-hanzi" | "build-hanzi")
                    .then(|| "zipeek-hanzi".to_owned()),
                category: String::new(),
                category_title: String::new(),
                category_order: 0,
                material_capability: String::new(),
                verdict_authority: String::new(),
                title: id.into(),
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
                session_hosts: vec![],
                preparations: vec![],
                configuration: ExerciseConfigurationRecord {
                    groups: vec![ExerciseParameterGroupRecord {
                        code: "settings".into(),
                        title: "Settings".into(),
                        ordinal: 0,
                    }],
                    bindings,
                    options,
                    exclusions: vec![],
                    visibility: vec![],
                    presets: vec![],
                    preset_values: vec![],
                },
            };
            let typed = ExerciseConfiguration::from_catalogue(
                &definition,
                None,
                &ExerciseParameterOverrides::new(),
            )
            .unwrap();
            let controls = typed.catalogue_controls(&definition).unwrap();
            for control in &controls {
                for option in &control.options {
                    if let Some(candidate) = &option.candidate {
                        candidate.validate_catalogue(&definition).unwrap();
                    }
                }
            }
            let overrides = typed.catalogue_overrides(&definition).unwrap();
            assert_eq!(
                typed,
                ExerciseConfiguration::from_catalogue(&definition, None, &overrides).unwrap(),
                "{id}"
            );
            typed.validate_catalogue(&definition).unwrap();
            if id == "sentence-translation" {
                let controls = typed.catalogue_controls(&definition).unwrap();
                assert_eq!(controls.len(), 5);
                let slots = controls
                    .iter()
                    .find(|control| control.binding.code == "show_slots")
                    .unwrap();
                let candidate = slots
                    .options
                    .iter()
                    .find(|option| option.value == ExerciseParameterValue::Boolean(true))
                    .unwrap()
                    .candidate
                    .as_ref()
                    .unwrap();
                let ExerciseConfiguration::SentenceTranslation(settings) = candidate else {
                    panic!("expected translation configuration");
                };
                assert!(settings.show_slots);
                candidate.validate_catalogue(&definition).unwrap();
            }

            if let ExerciseConfiguration::Matching(mut settings) = typed {
                settings.pair_count = if settings.pair_count == 2 { 3 } else { 2 };
                assert!(
                    ExerciseConfiguration::Matching(settings)
                        .validate_catalogue(&definition)
                        .is_err()
                );
            }
        }
    }

    #[test]
    fn typed_configuration_adapter_round_trips_all_compiled_production_defaults() {
        let mut count = 0;
        for definition in DEFINITIONS
            .iter()
            .filter(|definition| definition.identity != ExerciseId::TestExercise)
        {
            let id = definition.id();
            let resolved = defaults(id);
            assert_eq!(
                ExerciseConfiguration::apply_catalogue_parameters(id, &resolved).unwrap(),
                ExerciseConfiguration::for_exercise(id),
                "{id}"
            );
            count += 1;
        }
        assert_eq!(count, 22);
    }

    #[test]
    fn typed_adapter_preserves_format_order_and_translates_count_sets() {
        let mut resolved = defaults("multiple-choice");
        resolved.insert(
            "formats".into(),
            parameter(
                "formats",
                ResolvedExerciseValue::Collection(vec![
                    ExerciseParameterValue::Choice("audio-to-hanzi".into()),
                    ExerciseParameterValue::Choice("hanzi-to-meaning".into()),
                ]),
            ),
        );
        resolved.insert(
            "counts.audio".into(),
            parameter(
                "counts.audio",
                ResolvedExerciseValue::Collection(vec![
                    ExerciseParameterValue::Integer(6),
                    ExerciseParameterValue::Integer(4),
                ]),
            ),
        );
        let ExerciseConfiguration::MultipleChoice(configuration) =
            ExerciseConfiguration::apply_catalogue_parameters("multiple-choice", &resolved)
                .unwrap()
        else {
            panic!("expected multiple-choice configuration");
        };
        assert_eq!(
            configuration.formats,
            ["audio-to-hanzi", "hanzi-to-meaning"]
        );
        assert_eq!(
            configuration.counts.audio.values().collect::<Vec<_>>(),
            [4, 6]
        );
        assert_eq!(configuration.counts.text.values().collect::<Vec<_>>(), [4]);
    }

    #[test]
    fn missing_fields_and_invalid_execution_values_are_rejected() {
        assert!(
            ExerciseConfiguration::apply_catalogue_parameters("matching", &BTreeMap::new())
                .is_err()
        );
        let mut resolved = defaults("type");
        resolved.insert(
            "answer_kind".into(),
            parameter(
                "answer_kind",
                ResolvedExerciseValue::Scalar(ExerciseParameterValue::Choice("hanzi".into())),
            ),
        );
        assert!(matches!(
            ExerciseConfiguration::apply_catalogue_parameters("type", &resolved),
            Err(CatalogueConfigurationError::InvalidConfiguration(_))
        ));
        let mut resolved = defaults("matching");
        resolved.insert(
            "pair_count".into(),
            parameter(
                "pair_count",
                ResolvedExerciseValue::Scalar(ExerciseParameterValue::Integer(8)),
            ),
        );
        assert!(ExerciseConfiguration::apply_catalogue_parameters("matching", &resolved).is_err());
    }
}
