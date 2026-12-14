use zipeek_exercises::definition::{definition as exercise_definition, is_quick_exercise};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::{
    character_hunt::Difficulty,
    practice_draft::{DraftError, MatchingColumnOrder, PracticeDraft, SessionLength, TranslationDirection},
};

use super::{
    PracticeExerciseOptions, PracticeMaterial, restore_profile_material,
};

const MAX_PROFILES: usize = 20;
const MAX_STORED_PROFILES_BYTES: usize = 262_144;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PracticeProfile {
    pub name: String,
    pub advanced: bool,
    exercises: Vec<String>,
    material: PracticeMaterial,
    fixed_rounds: Option<u16>,
    matching_formats: Vec<String>,
    multiple_choice_formats: Vec<String>,
    matching_reversed: bool,
    translation_direction: String,
    translation_word_bank: bool,
    hunt_difficulty: String,
    options: PracticeExerciseOptions,
}

impl PracticeProfile {
    pub fn capture(
        name: &str,
        advanced: bool,
        draft: &PracticeDraft,
        options: PracticeExerciseOptions,
    ) -> Result<Self, PracticeProfileError> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
            return Err(PracticeProfileError::InvalidName);
        }
        let profile = Self {
            name: name.to_owned(),
            advanced,
            exercises: draft.exercise_ids.iter().cloned().collect(),
            material: draft.material.clone(),
            fixed_rounds: match draft.length {
                SessionLength::Fixed(count) => Some(count),
                SessionLength::Endless => None,
            },
            matching_formats: draft
                .matching_formats
                .iter()
                .map(|variant| variant.seed_token().to_owned())
                .collect(),
            multiple_choice_formats: draft
                .multiple_choice_formats
                .iter()
                .map(|variant| variant.seed_token().to_owned())
                .collect(),
            matching_reversed: draft.matching_column_order == MatchingColumnOrder::Reversed,
            translation_direction: match draft.translation.direction {
                TranslationDirection::Mixed => "mixed",
                TranslationDirection::EnglishToChinese => "en-to-zh",
                TranslationDirection::ChineseToEnglish => "zh-to-en",
            }
            .to_owned(),
            translation_word_bank: draft.translation.use_word_bank,
            hunt_difficulty: draft.hunt_difficulty.key().to_owned(),
            options,
        };
        profile.restore()?;
        Ok(profile)
    }

    pub fn exercise_count(&self) -> usize {
        self.exercises.len()
    }

    pub fn restore(&self) -> Result<(PracticeDraft, PracticeExerciseOptions, bool), PracticeProfileError> {
        let mut draft = PracticeDraft::default();
        draft.exercise_ids.clear();
        for id in &self.exercises {
            if !draft.exercise_ids.insert(id.clone()) || exercise_definition(id).is_none() {
                return Err(PracticeProfileError::InvalidExercise);
            }
        }
        draft.material = self.material.clone();
        draft.length = self
            .fixed_rounds
            .map_or(SessionLength::Endless, SessionLength::Fixed);
        draft.matching_formats = parse_formats(&self.matching_formats, false)?;
        draft.multiple_choice_formats = parse_formats(&self.multiple_choice_formats, true)?;
        draft.matching_column_order = if self.matching_reversed {
            MatchingColumnOrder::Reversed
        } else {
            MatchingColumnOrder::Standard
        };
        draft.translation.direction = match self.translation_direction.as_str() {
            "mixed" => TranslationDirection::Mixed,
            "en-to-zh" => TranslationDirection::EnglishToChinese,
            "zh-to-en" => TranslationDirection::ChineseToEnglish,
            _ => return Err(PracticeProfileError::InvalidTranslationDirection),
        };
        draft.translation.use_word_bank = self.translation_word_bank;
        draft.hunt_difficulty = Difficulty::parse(&self.hunt_difficulty)
            .ok_or(PracticeProfileError::InvalidHuntDifficulty)?;
        draft
            .validate()
            .map_err(PracticeProfileError::InvalidConfiguration)?;
        if draft.exercise_ids.is_empty() || self.exercises.len() > 16 {
            return Err(PracticeProfileError::InvalidExerciseCount);
        }
        if !self.advanced
            && !draft
                .exercise_ids
                .iter()
                .all(|id| is_quick_exercise(id.as_str()))
        {
            return Err(PracticeProfileError::AdvancedExerciseInQuickProfile);
        }
        if !self.options.build_hanzi.valid()
            || !self.options.mosaic.valid()
            || !self.options.authored.valid()
            || !self.options.image_vocabulary.valid()
            || !self.material.valid_grammar()
            || !self.options.phrase_builder.valid()
        {
            return Err(PracticeProfileError::InvalidExerciseSettings);
        }
        Ok((draft, self.options, self.advanced))
    }
}

fn parse_formats(tokens: &[String], multiple_choice: bool) -> Result<Vec<ExerciseVariant>, PracticeProfileError> {
    let mut formats = Vec::new();
    for token in tokens {
        let variant = ExerciseVariant::from_seed_token(token)
            .ok_or_else(|| PracticeProfileError::UnknownFormat(token.clone()))?;
        if variant.is_mcq() != multiple_choice || formats.contains(&variant) {
            return Err(PracticeProfileError::IncompatibleFormats);
        }
        formats.push(variant);
    }
    Ok(formats)
}

fn validate(profiles: &[PracticeProfile]) -> Result<(), PracticeProfileError> {
    if profiles.len() > MAX_PROFILES {
        return Err(PracticeProfileError::TooManyProfiles);
    }
    for (index, profile) in profiles.iter().enumerate() {
        if profile.name.trim().is_empty()
            || profile.name.chars().count() > 64
            || profile.name.chars().any(char::is_control)
        {
            return Err(PracticeProfileError::InvalidName);
        }
        if profiles[..index]
            .iter()
            .any(|other| other.name.eq_ignore_ascii_case(&profile.name))
        {
            return Err(PracticeProfileError::DuplicateName);
        }
        profile.restore()?;
    }
    Ok(())
}

pub fn decode_profiles(raw: &str) -> Result<Vec<PracticeProfile>, PracticeProfileError> {
    if raw.len() > MAX_STORED_PROFILES_BYTES {
        return Err(PracticeProfileError::StorageLimit);
    }
    let mut records: Vec<Value> =
        serde_json::from_str(raw).map_err(PracticeProfileError::Json)?;
    for record in &mut records {
        restore_profile_material(record).map_err(PracticeProfileError::Material)?;
    }
    let profiles: Vec<PracticeProfile> = serde_json::from_value(Value::Array(records))
        .map_err(PracticeProfileError::Json)?;
    validate(&profiles)?;
    Ok(profiles)
}

pub fn encode_profiles(profiles: &[PracticeProfile]) -> Result<String, PracticeProfileError> {
    validate(profiles)?;
    let data = serde_json::to_string(profiles)?;
    if data.len() > MAX_STORED_PROFILES_BYTES {
        return Err(PracticeProfileError::StorageLimit);
    }
    Ok(data)
}

pub fn save_profile(profiles: &mut Vec<PracticeProfile>, profile: PracticeProfile) -> Result<(), PracticeProfileError> {
    let mut updated = profiles.clone();
    if let Some(existing) = updated.iter_mut().find(|item| item.name.eq_ignore_ascii_case(&profile.name)) {
        *existing = profile;
    } else {
        updated.push(profile);
    }
    encode_profiles(&updated)?;
    *profiles = updated;
    Ok(())
}

pub fn remove_profile(profiles: &mut Vec<PracticeProfile>, name: &str) -> Result<(), PracticeProfileError> {
    let index = profiles.iter().position(|profile| profile.name.eq_ignore_ascii_case(name))
        .ok_or(PracticeProfileError::NotFound)?;
    profiles.remove(index);
    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum PracticeProfileError {
    #[error("Invalid saved Practice profile name")]
    InvalidName,
    #[error("Saved profile has an unknown or duplicate exercise")]
    InvalidExercise,
    #[error("Saved profile has an invalid translation direction")]
    InvalidTranslationDirection,
    #[error("Saved profile requires at least one supported exercise")]
    InvalidExerciseCount,
    #[error("Saved Quick profile contains an Advanced exercise")]
    AdvancedExerciseInQuickProfile,
    #[error("Saved profile has invalid exercise settings")]
    InvalidExerciseSettings,
    #[error("Saved profile has duplicate or incompatible question formats")]
    IncompatibleFormats,
    #[error("Too many saved Practice profiles")]
    TooManyProfiles,
    #[error("Practice profile names must be unique")]
    DuplicateName,
    #[error("Saved Practice profiles exceed the storage limit")]
    StorageLimit,
    #[error("Saved profile has an invalid hunt difficulty")]
    InvalidHuntDifficulty,
    #[error("Practice profile not found")]
    NotFound,
    #[error("Invalid Practice profiles: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Invalid saved Practice material: {0}")]
    Material(String),
    #[error("Invalid saved Practice configuration: {0:?}")]
    InvalidConfiguration(DraftError),
    #[error("Unknown saved question format: {0}")]
    UnknownFormat(String),
}
