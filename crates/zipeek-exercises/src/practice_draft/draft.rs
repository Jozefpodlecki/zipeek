use crate::definition::supports_resumable_session_host;
use crate::material::MaterialPlan;
use crate::material::{PracticeMaterial, SentenceSource};

use crate::character_hunt::Difficulty;
use crate::definition::PRACTICE_PLAYLIST_ORDER;

use super::{
    DictionaryFilters, DraftError, HskBand, MatchingColumnOrder, PracticeDraft, SessionLength,
    TranslationDirection, TranslationOptions, VocabularySource,
};
use crate::definition::{DEFINITIONS, definition};
use zipeek_core::practice::ExerciseVariant;

impl Default for PracticeDraft {
    fn default() -> Self {
        Self {
            exercise_ids: ["multiple-choice".to_owned()].into_iter().collect(),
            material: PracticeMaterial::default(),
            length: SessionLength::Fixed(5),
            matching_formats: vec![ExerciseVariant::MatchingHanziMeaning],
            matching_column_order: MatchingColumnOrder::default(),
            multiple_choice_formats: vec![ExerciseVariant::MultipleChoiceHanziMeaning],
            hunt_difficulty: Difficulty::Medium,
            translation: TranslationOptions {
                direction: TranslationDirection::Mixed,
                use_word_bank: true,
            },
        }
    }
}

impl PracticeDraft {
    pub fn toggle_exercise(&mut self, id: &str) -> Result<(), DraftError> {
        if definition(id).is_none() {
            return Err(DraftError::UnknownExercise(id.to_owned()));
        }
        if !self.exercise_ids.remove(id) {
            self.exercise_ids.insert(id.to_owned());
        }
        Ok(())
    }

    pub fn supports_endless_session(&self) -> bool {
        !self.exercise_ids.is_empty()
            && self
                .exercise_ids
                .iter()
                .all(|id| supports_resumable_session_host(id))
    }

    pub fn supports_local_vocabulary_session(&self) -> bool {
        !self.exercise_ids.is_empty()
            && self
                .exercise_ids
                .iter()
                .all(|id| supports_resumable_session_host(id))
            && (self.translation_session_only()
                || matches!(self.length, SessionLength::Endless)
                || self.length.resumable_rounds().is_some())
    }

    pub fn translation_session_only(&self) -> bool {
        self.exercise_ids.len() == 1 && self.has_exercise("sentence-translation")
    }

    pub fn playlist_exercises(&self) -> Vec<&'static str> {
        PRACTICE_PLAYLIST_ORDER
            .into_iter()
            .filter(|id| self.has_exercise(id))
            .collect()
    }

    pub fn has_exercise(&self, id: &str) -> bool {
        self.exercise_ids.contains(id)
    }

    pub fn set_format(
        &mut self,
        variant: ExerciseVariant,
        enabled: bool,
    ) -> Result<(), DraftError> {
        let family = if variant.is_mcq() {
            &mut self.multiple_choice_formats
        } else {
            &mut self.matching_formats
        };
        if enabled {
            if !family.contains(&variant) {
                family.push(variant);
            }
        } else {
            family.retain(|saved| *saved != variant);
        }
        Ok(())
    }

    pub fn selected_formats(&self) -> Vec<ExerciseVariant> {
        ExerciseVariant::CANONICAL
            .into_iter()
            .filter(|variant| {
                self.matching_formats.contains(variant)
                    || self.multiple_choice_formats.contains(variant)
            })
            .collect()
    }

    pub fn active_formats(&self) -> Vec<ExerciseVariant> {
        self.selected_formats()
            .into_iter()
            .filter(|variant| {
                if variant.is_mcq() {
                    self.has_exercise("multiple-choice")
                } else {
                    self.has_exercise("matching")
                }
            })
            .collect()
    }

    pub fn validate_exercise_settings(&self) -> Result<(), DraftError> {
        for variant in &self.matching_formats {
            if variant.is_mcq() {
                return Err(DraftError::IncompatibleFormat(*variant));
            }
        }
        for variant in &self.multiple_choice_formats {
            if !variant.is_mcq() {
                return Err(DraftError::IncompatibleFormat(*variant));
            }
        }
        for formats in [&self.matching_formats, &self.multiple_choice_formats] {
            for (index, variant) in formats.iter().enumerate() {
                if formats[index + 1..].contains(variant) {
                    return Err(DraftError::DuplicateExerciseFormat(*variant));
                }
            }
        }
        if self.has_exercise("matching") && self.matching_formats.is_empty() {
            return Err(DraftError::MissingExerciseFormat("matching".into()));
        }
        if self.has_exercise("multiple-choice") && self.multiple_choice_formats.is_empty() {
            return Err(DraftError::MissingExerciseFormat("multiple-choice".into()));
        }
        Ok(())
    }

    pub fn configuration_tabs(&self) -> Vec<&'static str> {
        let mut tabs = vec!["general"];
        let mut selected = DEFINITIONS
            .iter()
            .filter(|entry| self.has_exercise(entry.id()))
            .collect::<Vec<_>>();
        selected.sort_by_key(|entry| entry.presentation.configuration_order);
        tabs.extend(selected.into_iter().map(|entry| entry.presentation.tab));
        tabs
    }

    pub fn accepts_saved_sentences(&self) -> bool {
        DEFINITIONS
            .iter()
            .any(|entry| self.has_exercise(entry.id()) && entry.material.accepts_saved_sentences())
    }

    pub fn uses_saved_sentences(&self) -> bool {
        self.accepts_saved_sentences() && self.material.sentences.is_saved()
    }

    pub fn requires_vocabulary(&self) -> bool {
        MaterialPlan::from_draft(self).map_or(true, |plan| plan.vocabulary.is_some())
    }

    pub fn supports_recall_review(&self) -> bool {
        !self.exercise_ids.is_empty()
            && self
                .exercise_ids
                .iter()
                .all(|id| matches!(id.as_str(), "multiple-choice" | "matching"))
    }

    pub fn validate(&self) -> Result<(), DraftError> {
        if self.has_exercise("sentence-builder") && !self.material.builder_sentences.valid() {
            return Err(DraftError::InvalidSentenceSource);
        }
        if !self.material.valid_grammar() {
            return Err(DraftError::InvalidGrammarSelection);
        }
        if self.accepts_saved_sentences()
            && matches!(&self.material.sentences, SentenceSource::PersonalSets(ids) if ids.is_empty() || ids.len() > 32)
        {
            return Err(DraftError::NoDictionaryFilters);
        }
        if self.exercise_ids.is_empty() {
            return Err(DraftError::NoExercises);
        }
        for id in &self.exercise_ids {
            if definition(id).is_none() {
                return Err(DraftError::UnknownExercise(id.clone()));
            }
        }
        if self.requires_vocabulary() {
            if self.material.vocabulary.includes_recall() && !self.supports_recall_review() {
                return Err(DraftError::UnsupportedRecallReviewExercise);
            }
            match &self.material.vocabulary {
                VocabularySource::Composed(material) => material.validate()?,
                VocabularySource::PersonalSet { reference } if reference.trim().is_empty() => {
                    return Err(DraftError::EmptyPersonalSetReference);
                }
                VocabularySource::Dictionary(filters)
                    if filters.hsk.is_empty()
                        && filters.categories.is_empty()
                        && filters.parts_of_speech.is_empty() =>
                {
                    return Err(DraftError::NoDictionaryFilters);
                }
                VocabularySource::Dictionary(filters) => {
                    for band in &filters.hsk {
                        HskBand::new(band.system, band.level)?;
                    }
                }
                _ => {}
            }
        }
        self.validate_exercise_settings()?;
        if matches!(self.length, SessionLength::Fixed(0))
            || (matches!(self.length, SessionLength::Endless)
                && !self.supports_endless_session()
                && !self.translation_session_only())
        {
            return Err(DraftError::InvalidSessionLength);
        }
        Ok(())
    }

    pub fn validate_for_scored_session(&self) -> Result<(), DraftError> {
        self.validate()?;
        #[cfg(debug_assertions)]
        if self.has_exercise("test-exercise") {
            return Err(DraftError::UnsupportedAssessment(
                "test-exercise".to_owned(),
            ));
        }
        for id in &self.exercise_ids {
            if matches!(
                id.as_str(),
                "speaking"
                    | "listening-choice"
                    | "image-vocabulary"
                    | "character-hunt"
                    | "type"
                    | "character-builder"
                    | "word-mosaics"
                    | "fill-blank"
                    | "audio-dictation"
                    | "sentence-builder"
                    | "sentence-transformation"
                    | "spot-mistake"
                    | "write-hanzi"
                    | "build-hanzi"
            ) {
                return Err(DraftError::UnsupportedAssessment(id.clone()));
            }
        }
        Ok(())
    }
}
