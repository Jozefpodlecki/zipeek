use std::collections::BTreeSet;

use serde::de::DeserializeOwned;
use serde_json::Value;
use zipeek_core::material::{MaterialSetId, SentenceSetId};
use zipeek_exercises::material::{GrammarSelection, PracticeMaterial, SentenceSource};
use zipeek_exercises::practice_draft::{
    DictionaryFilters, HskBand, VocabularyMaterial, VocabularySource,
};

use super::SessionVocabulary;

fn take<T: DeserializeOwned>(record: &mut Value, key: &str) -> Result<T, String> {
    serde_json::from_value(
        record
            .as_object_mut()
            .ok_or("Expected stored object")?
            .remove(key)
            .unwrap_or(Value::Null),
    )
    .map_err(|error| format!("Invalid stored {key}: {error}"))
}

fn grammar(options: &mut Value, key: &str) -> Result<GrammarSelection, String> {
    let Some(value) = options
        .as_object_mut()
        .ok_or("Expected stored grammar options")?
        .remove(key)
    else {
        return Ok(GrammarSelection::default());
    };
    let selection: GrammarSelection =
        serde_json::from_value(value).map_err(|error| error.to_string())?;
    if !selection.valid() {
        return Err("Invalid stored grammar selection".into());
    }
    Ok(selection)
}

fn transformation_grammar(options: &mut Value) -> Result<GrammarSelection, String> {
    let index = options
        .as_object_mut()
        .and_then(|object| object.remove("pattern_index"));
    if let Some(index) = index {
        if options
            .get("patterns")
            .is_some_and(|value| !value.is_null())
        {
            return Err("Conflicting stored grammar selections".into());
        }
        options
            .as_object_mut()
            .ok_or("Expected stored transformation options")?
            .remove("patterns");
        return match index.as_u64() {
            Some(0) => Ok(GrammarSelection::default()),
            Some(1) => Ok(GrammarSelection::default().toggle(130)),
            Some(2) => Ok(GrammarSelection::default().toggle(104)),
            Some(3) => Ok(GrammarSelection::default().toggle(28)),
            _ => Err("Invalid stored grammar index".into()),
        };
    }
    if options.get("patterns").is_none() {
        return Err("Missing stored transformation grammar".into());
    }
    grammar(options, "patterns")
}

fn option_grammar(options: &mut Value, material: &mut PracticeMaterial) -> Result<(), String> {
    material.narrative_grammar = grammar(options, "narrative_patterns")?;
    let transformation = options
        .get_mut("sentence_transformation")
        .ok_or("Missing stored transformation options")?;
    material.transformation_grammar = transformation_grammar(transformation)?;
    Ok(())
}

pub fn restore_profile_material(record: &mut Value) -> Result<(), String> {
    if record.get("material").is_some() {
        return Ok(());
    }
    let mut material = PracticeMaterial::default();
    let composed = take::<Option<VocabularyMaterial>>(record, "vocabulary_material")?;
    let personal: Option<String> = take(record, "personal_set")?;
    let acquired: Option<MaterialSetId> = take(record, "acquired_set")?;
    let recall: Option<bool> = take(record, "recall_review")?;
    let hsk: Vec<(u8, u8)> = take(record, "hsk")?;
    let categories: BTreeSet<String> = take(record, "categories")?;
    let parts_of_speech: BTreeSet<String> = take(record, "parts_of_speech")?;
    let sources = usize::from(composed.is_some())
        + usize::from(personal.is_some())
        + usize::from(acquired.is_some())
        + usize::from(recall == Some(true));
    if sources > 1
        || (sources == 1
            && (!hsk.is_empty() || !categories.is_empty() || !parts_of_speech.is_empty()))
    {
        return Err("Conflicting stored vocabulary sources".into());
    }
    material.vocabulary = if let Some(composed) = composed {
        VocabularySource::Composed(composed)
    } else if let Some(reference) = personal {
        VocabularySource::PersonalSet { reference }
    } else if let Some(id) = acquired {
        VocabularySource::AcquiredSet(id)
    } else if recall == Some(true) {
        VocabularySource::RecallReview
    } else {
        VocabularySource::Dictionary(DictionaryFilters {
            hsk: hsk
                .into_iter()
                .map(|(system, level)| HskBand { system, level })
                .collect(),
            categories,
            parts_of_speech,
        })
    };
    let sets: Option<Vec<SentenceSetId>> = take(record, "sentence_sets")?;
    let source: Option<String> = take(record, "sentence_source")?;
    if sets.is_some() && source.is_some() {
        return Err("Conflicting stored sentence sources".into());
    }
    material.sentences = match (sets, source.as_deref()) {
        (Some(ids), None) if !ids.is_empty() && ids.len() <= 32 => {
            SentenceSource::PersonalSets(ids.into_iter().collect())
        }
        (None, Some("all")) => SentenceSource::AllSaved,
        (None, Some(id)) => {
            SentenceSource::PersonalSet(id.parse().map_err(|_| "Invalid stored Sentence Set")?)
        }
        (None, None) => SentenceSource::GeneratedFromVocabulary,
        _ => return Err("Invalid stored Sentence Sets".into()),
    };
    option_grammar(&mut record["options"], &mut material)?;
    record["material"] = serde_json::to_value(material).map_err(|error| error.to_string())?;
    Ok(())
}

pub fn restore_session_material(record: &mut Value) -> Result<(), String> {
    if record.get("material").is_some() {
        return Ok(());
    }
    let vocabulary: SessionVocabulary =
        serde_json::from_value(record["vocabulary"].clone()).map_err(|error| error.to_string())?;
    let mut material = vocabulary.material();
    if !record["sentences"].is_null() {
        material.sentences = SentenceSource::AllSaved;
    }
    let configurations = record["exercise_configurations"]
        .as_object_mut()
        .ok_or("Missing saved exercise configurations")?;
    let mut narrative = None;
    let mut transformation = None;
    for (id, configuration) in configurations.iter_mut() {
        let kind = configuration["kind"]
            .as_str()
            .ok_or("Missing exercise kind")?
            .to_owned();
        if kind == "sentence_transformation" {
            let selection = transformation_grammar(&mut configuration["settings"])?;
            if transformation.is_some_and(|previous| previous != selection) {
                material
                    .transformation_overrides
                    .insert(id.clone(), selection);
            } else {
                transformation = Some(selection);
            }
        }
        if matches!(
            kind.as_str(),
            "story_builder"
                | "reading_comprehension"
                | "conversation_practice"
                | "dialogue_response"
        ) {
            let values = configuration["settings"]
                .as_array_mut()
                .ok_or("Invalid stored narrative configuration")?;
            if !(1..=2).contains(&values.len()) {
                return Err("Invalid stored narrative configuration".into());
            }
            let selection: GrammarSelection = match values.get(1) {
                Some(value) => {
                    serde_json::from_value(value.clone()).map_err(|error| error.to_string())?
                }
                None => GrammarSelection::default(),
            };
            if narrative.is_some_and(|previous| previous != selection) {
                material.narrative_overrides.insert(id.clone(), selection);
            } else {
                narrative = Some(selection);
            }
            configuration["settings"] = values[0].clone();
        }
    }
    material.narrative_grammar = narrative.unwrap_or_default();
    material.transformation_grammar = transformation.unwrap_or_default();
    record["material"] = serde_json::to_value(material).map_err(|error| error.to_string())?;
    Ok(())
}
