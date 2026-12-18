use crate::character_hunt::Difficulty as HuntDifficulty;
use crate::material::PracticeMaterial;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use zipeek_core::WordId;
use zipeek_core::material::MaterialSetId;
use zipeek_core::{HskLevel, HskSystem, practice::ExerciseVariant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct HskBand {
    pub system: u8,
    pub level: u8,
}

impl HskBand {
    pub fn new(system: u8, level: u8) -> Result<Self, DraftError> {
        let supported = HskSystem::from_number(system)
            .is_some_and(|system| HskLevel::try_from((system, i32::from(level))).is_ok());
        if supported {
            Ok(Self { system, level })
        } else {
            Err(DraftError::InvalidHskBand { system, level })
        }
    }

    pub fn from_level(level: HskLevel) -> Self {
        let system = level.system().number();
        Self {
            system,
            level: level.as_i32() as u8,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DictionaryFilters {
    pub hsk: BTreeSet<HskBand>,
    pub categories: BTreeSet<String>,
    pub parts_of_speech: BTreeSet<String>,
}

impl DictionaryFilters {
    pub fn matches(&self, candidate: &VocabularyCandidate<'_>) -> bool {
        (self.hsk.is_empty() || candidate.hsk.iter().any(|band| self.hsk.contains(band)))
            && (self.categories.is_empty()
                || candidate
                    .categories
                    .iter()
                    .any(|category| self.categories.contains(*category)))
            && (self.parts_of_speech.is_empty()
                || candidate
                    .parts_of_speech
                    .iter()
                    .any(|pos| self.parts_of_speech.contains(*pos)))
    }

    pub fn add_category(&mut self, category: &str) -> Result<bool, DraftError> {
        let normalized = category.trim().to_lowercase();
        if normalized.is_empty()
            || normalized.len() > 64
            || !normalized
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
        {
            return Err(DraftError::EmptyCategory);
        }
        Ok(self.categories.insert(normalized))
    }

    pub fn remove_category(&mut self, category: &str) -> bool {
        self.categories.remove(&category.trim().to_lowercase())
    }
}

impl Default for DictionaryFilters {
    fn default() -> Self {
        Self {
            hsk: [HskBand::new(3, 1).expect("default HSK band is valid")]
                .into_iter()
                .collect(),
            categories: BTreeSet::new(),
            parts_of_speech: BTreeSet::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VocabularyCandidate<'a> {
    pub hsk: &'a [HskBand],
    pub categories: &'a [&'a str],
    pub parts_of_speech: &'a [&'a str],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VocabularySource {
    PersonalSet { reference: String },
    AcquiredSet(MaterialSetId),
    RecallReview,
    Dictionary(DictionaryFilters),
    Composed(VocabularyMaterial),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum VocabularyCollectionRef {
    Personal(String),
    Acquired(MaterialSetId),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VocabularyCombination {
    #[default]
    Union,
    FilterCollections,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VocabularyMaterial {
    pub dictionary: Option<DictionaryFilters>,
    pub collections: BTreeSet<VocabularyCollectionRef>,
    #[serde(with = "word_ids")]
    pub individual_words: BTreeSet<WordId>,
    pub include_recall: bool,
    pub combination: VocabularyCombination,
}

mod word_ids {
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
    use std::collections::BTreeSet;
    use zipeek_core::WordId;

    pub fn serialize<S: Serializer>(
        ids: &BTreeSet<WordId>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        ids.iter()
            .map(|id| id.as_i32())
            .collect::<Vec<_>>()
            .serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<BTreeSet<WordId>, D::Error> {
        let values = Vec::<i64>::deserialize(deserializer)?;
        if values.len() > 1000 {
            return Err(D::Error::custom("Too many selected words"));
        }
        values
            .into_iter()
            .map(|value| WordId::try_from(value).map_err(D::Error::custom))
            .collect()
    }
}

impl VocabularyMaterial {
    pub fn from_source(source: &VocabularySource) -> Self {
        let mut material = Self::default();
        match source {
            VocabularySource::Dictionary(filters) => material.dictionary = Some(filters.clone()),
            VocabularySource::PersonalSet { reference } => {
                material
                    .collections
                    .insert(VocabularyCollectionRef::Personal(reference.clone()));
            }
            VocabularySource::AcquiredSet(id) => {
                material
                    .collections
                    .insert(VocabularyCollectionRef::Acquired(id.clone()));
            }
            VocabularySource::RecallReview => material.include_recall = true,
            VocabularySource::Composed(value) => return value.clone(),
        }
        material
    }

    pub fn has_explicit_sources(&self) -> bool {
        !self.collections.is_empty() || !self.individual_words.is_empty() || self.include_recall
    }

    pub fn has_acquired(&self) -> bool {
        self.collections
            .iter()
            .any(|item| matches!(item, VocabularyCollectionRef::Acquired(_)))
    }

    pub fn validate(&self) -> Result<(), DraftError> {
        if !self.has_explicit_sources() && self.dictionary.is_none() {
            return Err(DraftError::NoDictionaryFilters);
        }
        if self.combination == VocabularyCombination::FilterCollections
            && (self.dictionary.is_none() || !self.has_explicit_sources())
        {
            return Err(DraftError::NoDictionaryFilters);
        }
        if self.collections.len() > 250 || self.individual_words.len() > 1000 {
            return Err(DraftError::NoDictionaryFilters);
        }
        for item in &self.collections {
            if let VocabularyCollectionRef::Personal(id) = item {
                if id.len() != 32
                    || !id
                        .bytes()
                        .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
                {
                    return Err(DraftError::EmptyPersonalSetReference);
                }
            }
        }
        if let Some(filters) = &self.dictionary {
            if filters.hsk.is_empty()
                && filters.categories.is_empty()
                && filters.parts_of_speech.is_empty()
            {
                return Err(DraftError::NoDictionaryFilters);
            }
            for band in &filters.hsk {
                HskBand::new(band.system, band.level)?;
            }
        }
        Ok(())
    }
}

impl VocabularySource {
    pub fn dictionary_filters(&self) -> Option<&DictionaryFilters> {
        match self {
            Self::Dictionary(filters) => Some(filters),
            Self::Composed(material) => material.dictionary.as_ref(),
            _ => None,
        }
    }

    pub fn dictionary_filters_mut(&mut self) -> Option<&mut DictionaryFilters> {
        match self {
            Self::Dictionary(filters) => Some(filters),
            Self::Composed(material) => material.dictionary.as_mut(),
            _ => None,
        }
    }

    pub fn includes_recall(&self) -> bool {
        matches!(self, Self::RecallReview)
            || matches!(self, Self::Composed(material) if material.include_recall)
    }

    pub fn includes_acquired(&self) -> bool {
        matches!(self, Self::AcquiredSet(_))
            || matches!(self, Self::Composed(material) if material.has_acquired())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionLength {
    Endless,
    Fixed(u16),
}

impl SessionLength {
    pub fn resumable_rounds(&self) -> Option<usize> {
        match self {
            Self::Fixed(count) if (1..=20).contains(count) => Some(usize::from(*count)),
            Self::Endless | Self::Fixed(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranslationOptions {
    pub direction: TranslationDirection,
    pub use_word_bank: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranslationDirection {
    ChineseToEnglish,
    EnglishToChinese,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MatchingColumnOrder {
    #[default]
    Standard,
    Reversed,
}

impl MatchingColumnOrder {
    pub const fn query_value(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Reversed => "reversed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PracticeDraft {
    pub exercise_ids: BTreeSet<String>,
    pub material: PracticeMaterial,
    pub length: SessionLength,
    pub translation: TranslationOptions,
    pub matching_formats: Vec<ExerciseVariant>,
    pub matching_column_order: MatchingColumnOrder,
    pub multiple_choice_formats: Vec<ExerciseVariant>,
    pub hunt_difficulty: HuntDifficulty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftError {
    NoExercises,
    InvalidGrammarSelection,
    InvalidSentenceSource,
    UnknownExercise(String),
    EmptyPersonalSetReference,
    NoDictionaryFilters,
    UnsupportedRecallReviewExercise,
    InvalidHskBand { system: u8, level: u8 },
    EmptyCategory,
    InvalidSessionLength,
    UnsupportedAssessment(String),
    IncompatibleFormat(ExerciseVariant),
    DuplicateExerciseFormat(ExerciseVariant),
    MissingExerciseFormat(String),
}

impl std::fmt::Display for DraftError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoExercises => write!(f, "No exercises selected"),
            Self::InvalidGrammarSelection => write!(f, "Invalid grammar selection"),
            Self::InvalidSentenceSource => write!(f, "Invalid sentence source"),
            Self::UnknownExercise(name) => write!(f, "Unknown exercise: {name}"),
            Self::EmptyPersonalSetReference => write!(f, "Personal set reference cannot be empty"),
            Self::NoDictionaryFilters => write!(f, "No dictionary filters selected"),
            Self::UnsupportedRecallReviewExercise => {
                write!(f, "Exercise is not supported for recall review")
            }
            Self::InvalidHskBand { system, level } => {
                write!(f, "Invalid HSK band: system {system}, level {level}")
            }
            Self::EmptyCategory => write!(f, "Category cannot be empty"),
            Self::InvalidSessionLength => write!(f, "Invalid session length"),
            Self::UnsupportedAssessment(name) => {
                write!(f, "Unsupported assessment: {name}")
            }
            Self::IncompatibleFormat(variant) => {
                write!(f, "Incompatible exercise format: {variant:?}")
            }
            Self::DuplicateExerciseFormat(variant) => {
                write!(f, "Duplicate exercise format: {variant:?}")
            }
            Self::MissingExerciseFormat(name) => {
                write!(f, "Missing exercise format for: {name}")
            }
        }
    }
}

impl std::error::Error for DraftError {}

#[cfg(test)]
mod local_session_length_tests {
    use super::SessionLength;

    #[test]
    fn authored_tile_sessions_require_bounded_positive_round_counts() {
        for count in [1, 5, 10, 20] {
            assert_eq!(
                SessionLength::Fixed(count).resumable_rounds(),
                Some(count as usize)
            );
        }
        for count in [0, 21, u16::MAX] {
            assert_eq!(SessionLength::Fixed(count).resumable_rounds(), None);
        }
        assert_eq!(SessionLength::Endless.resumable_rounds(), None);
    }
}
