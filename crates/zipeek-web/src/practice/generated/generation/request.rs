use std::collections::HashMap;

use super::error::GenerationError;

use zipeek_exercises::{ai_narrative::NarrativeSettings, image_questions::ImageVocabularyOptions};
use zipeek_services::image::ImageService;

use crate::settings::preferences::PreferencesService;
use crate::platform::ai::AiRuntime;
use crate::platform::database::queries::WordQueryService;

pub(crate) struct GenerationRequest<'a> {
    pub exercise_id: &'a str,
    pub vocabulary: &'a HashMap<String, String>,
    pub seed: u64,
    pub translation_direction: &'a str,
    pub translation_ordinal: usize,
    pub transformation_pattern: crate::practice::grammar_selection::GrammarSelection,
    pub matching_pairs: Option<u8>,
    pub narrative: NarrativeSettings,
    pub narrative_patterns: crate::practice::grammar_selection::GrammarSelection,
    pub image_options: ImageVocabularyOptions,
}

pub(crate) struct GenerationServices<'a> {
    pub word_queries: &'a WordQueryService,
    pub preferences: &'a PreferencesService,
    pub image: &'a ImageService,
    pub ai_client: &'a AiRuntime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GenerationKind {
    Matching,
    StoryBuilder,
    ReadingComprehension,
    ConversationPractice,
    SentenceTranslation,
    SentenceTransformation,
    ImageVocabulary,
}

impl TryFrom<&str> for GenerationKind {
    type Error = GenerationError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "matching" => Ok(Self::Matching),
            "story-builder" => Ok(Self::StoryBuilder),
            "reading-comprehension" => Ok(Self::ReadingComprehension),
            "conversation-practice" => Ok(Self::ConversationPractice),
            "sentence-transformation" => Ok(Self::SentenceTransformation),
            "sentence-translation" => Ok(Self::SentenceTranslation),
            "image-vocabulary" => Ok(Self::ImageVocabulary),
            _ => Err(GenerationError::UnsupportedExercise),
        }
    }
}
