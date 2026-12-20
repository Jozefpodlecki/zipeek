use super::*;
use crate::practice_draft::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuilderSentenceSource {
    #[default]
    BuiltIn,
    GeneratedFromVocabulary,
    Saved(SentenceSource),
}

impl BuilderSentenceSource {
    pub fn saved(&self) -> Option<&SentenceSource> {
        match self {
            Self::BuiltIn | Self::GeneratedFromVocabulary => None,
            Self::Saved(source) => Some(source),
        }
    }

    pub fn generated(&self) -> bool {
        matches!(self, Self::GeneratedFromVocabulary)
    }

    pub fn valid(&self) -> bool {
        self.saved().is_none_or(SentenceSource::valid_saved_selection)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PracticeMaterial {
    pub vocabulary: VocabularySource,
    pub sentences: SentenceSource,
    #[serde(default)]
    pub builder_sentences: BuilderSentenceSource,
    pub transformation_grammar: GrammarSelection,
    pub narrative_grammar: GrammarSelection,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub transformation_overrides: BTreeMap<String, GrammarSelection>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub narrative_overrides: BTreeMap<String, GrammarSelection>,
}

impl Default for PracticeMaterial {
    fn default() -> Self {
        Self {
            vocabulary: VocabularySource::Dictionary(DictionaryFilters::default()),
            sentences: SentenceSource::default(),
            builder_sentences: BuilderSentenceSource::default(),
            transformation_grammar: GrammarSelection::default(),
            narrative_grammar: GrammarSelection::default(),
            transformation_overrides: BTreeMap::new(),
            narrative_overrides: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GrammarMaterialEdit {
    Transformation(GrammarSelection),
    Narrative(GrammarSelection),
}

impl PracticeMaterial {
    pub fn apply_grammar_material(&mut self, edit: GrammarMaterialEdit) {
        match edit {
            GrammarMaterialEdit::Transformation(patterns) if patterns.valid() => {
                self.transformation_grammar = patterns;
                self.transformation_overrides.clear();
            }
            GrammarMaterialEdit::Narrative(patterns) if patterns.valid() => {
                self.narrative_grammar = patterns;
                self.narrative_overrides.clear();
            }
            _ => {}
        }
    }

    pub fn transformation_for(&self, configuration: &str) -> GrammarSelection {
        self.transformation_overrides
            .get(configuration)
            .cloned()
            .unwrap_or_else(|| self.transformation_grammar.clone())
    }

    pub fn narrative_for(&self, configuration: &str) -> GrammarSelection {
        self.narrative_overrides
            .get(configuration)
            .cloned()
            .unwrap_or_else(|| self.narrative_grammar.clone())
    }

    pub fn valid_grammar(&self) -> bool {
        self.transformation_grammar.valid()
            && self.narrative_grammar.valid()
            && self.transformation_overrides.len() <= 1000
            && self.narrative_overrides.len() <= 1000
            && self
                .transformation_overrides
                .iter()
                .chain(self.narrative_overrides.iter())
                .all(|(key, selection)| !key.is_empty() && key.len() <= 128 && selection.valid())
    }
}
