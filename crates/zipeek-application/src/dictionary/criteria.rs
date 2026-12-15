use serde::Deserialize;
use std::collections::BTreeSet;
use zipeek_core::HskLevel;



#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LexicalFilter {
    EntryType(BrowseEntryType),
    ExpressionSubtype(String),
    Hsk(HskLevel),
    PartOfSpeech(String),
    Category(String),
}

impl LexicalFilter {
    pub fn fallback_label(&self) -> String {
        match self {
            Self::EntryType(value) => value.label().to_owned(),
            Self::Hsk(value) => value.badge_label(),
            Self::PartOfSpeech(value) | Self::Category(value) | Self::ExpressionSubtype(value) => {
                value.clone()
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BrowseFilter {
    Field(BrowseField),
    Lexical(LexicalFilter),
}

impl BrowseFilter {
    pub fn fallback_label(&self) -> String {
        match self {
            Self::Field(value) => BrowseField::OPTIONS
                .iter()
                .find(|(field, _)| field == value)
                .map_or_else(String::new, |(_, label)| (*label).to_owned()),
            Self::Lexical(value) => value.fallback_label(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LexicalCriteria {
    pub entry_type: BrowseEntryType,
    pub expression_subtype: Option<String>,
    pub hsk: Option<HskLevel>,
    pub part_of_speech: BTreeSet<String>,
    pub categories: BTreeSet<String>,
}

impl LexicalCriteria {
    pub fn selected(&self) -> Vec<LexicalFilter> {
        let mut selected = Vec::new();
        if self.entry_type != BrowseEntryType::All {
            selected.push(LexicalFilter::EntryType(self.entry_type));
        }
        if let Some(value) = &self.expression_subtype {
            selected.push(LexicalFilter::ExpressionSubtype(value.clone()));
        }
        if let Some(level) = self.hsk {
            selected.push(LexicalFilter::Hsk(level));
        }
        selected.extend(
            self.part_of_speech
                .iter()
                .cloned()
                .map(LexicalFilter::PartOfSpeech),
        );
        selected.extend(self.categories.iter().cloned().map(LexicalFilter::Category));
        selected
    }

    pub fn add(&mut self, filter: LexicalFilter) {
        match filter {
            LexicalFilter::EntryType(value) => {
                self.entry_type = value;
                self.expression_subtype = None;
            }
            LexicalFilter::ExpressionSubtype(value) => {
                self.entry_type = BrowseEntryType::All;
                self.expression_subtype = Some(value);
            }
            LexicalFilter::Hsk(value) => self.hsk = Some(value),
            LexicalFilter::PartOfSpeech(value) => {
                self.part_of_speech.insert(value);
            }
            LexicalFilter::Category(value) => {
                self.categories.insert(value);
            }
        }
    }

    pub fn remove(&mut self, filter: &LexicalFilter) {
        match filter {
            LexicalFilter::EntryType(_) => self.entry_type = BrowseEntryType::All,
            LexicalFilter::ExpressionSubtype(_) => self.expression_subtype = None,
            LexicalFilter::Hsk(_) => self.hsk = None,
            LexicalFilter::PartOfSpeech(value) => {
                self.part_of_speech.remove(value);
            }
            LexicalFilter::Category(value) => {
                self.categories.remove(value);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PronunciationEligibility {
    pub include_single_character: bool,
    pub include_classifier_only: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TranscriptionSystem {
    Pinyin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeaningSearchLanguage {
    English,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeaningSearchMode {
    GlossesAndFullText,
    FullText,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrowseField {
    #[default]
    All,
    WrittenForm,
    Transcription(TranscriptionSystem),
    Meaning {
        language: MeaningSearchLanguage,
        mode: MeaningSearchMode,
    },
}

impl BrowseField {
    pub const PINYIN: Self = Self::Transcription(TranscriptionSystem::Pinyin);
    pub const ENGLISH: Self = Self::Meaning {
        language: MeaningSearchLanguage::English,
        mode: MeaningSearchMode::GlossesAndFullText,
    };
    pub const ENGLISH_FTS: Self = Self::Meaning {
        language: MeaningSearchLanguage::English,
        mode: MeaningSearchMode::FullText,
    };

    pub const OPTIONS: [(Self, &'static str); 5] = [
        (Self::All, "All fields"),
        (Self::WrittenForm, "Search Hanzi"),
        (Self::PINYIN, "Search Pinyin"),
        (Self::ENGLISH, "English meanings"),
        (Self::ENGLISH_FTS, "English relevance"),
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrowseEntryType {
    #[default]
    All,
    Word,
    Idiom,
    Proverb,
    OtherExpression,
}

impl BrowseEntryType {
    pub const OPTIONS: [(Self, &'static str); 5] = [
        (Self::All, "All entry types"),
        (Self::Word, "Words"),
        (Self::Idiom, "Idioms"),
        (Self::Proverb, "Proverbs"),
        (Self::OtherExpression, "Other expressions"),
    ];

    pub fn label(self) -> &'static str {
        Self::OPTIONS
            .iter()
            .find(|(value, _)| *value == self)
            .map_or("All entry types", |(_, label)| *label)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BrowseFilterKind {
    PartOfSpeech,
    Category,
    ExpressionSubtype,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BrowseFilterMetadata {
    pub kind: BrowseFilterKind,
    pub value: String,
    pub label: String,
}

