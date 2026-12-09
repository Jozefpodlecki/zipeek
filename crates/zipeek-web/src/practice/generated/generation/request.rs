use crate::practice::grammar_selection::GrammarSelection;
use std::collections::HashMap;

use super::error::GenerationError;

use zipeek_exercises::{ai_narrative::NarrativeSettings, image_questions::ImageVocabularyOptions};
use zipeek_services::image::ImageService;

use crate::courses::MaterialRepository;
use crate::platform::ai::AiRuntime;
use crate::practice::PracticeRepository;
use crate::settings::PreferencesService;

pub struct GenerationRequest<'a> {
    pub exercise_id: &'a str,
    pub vocabulary: &'a HashMap<String, String>,
    pub saved_sentences: Option<&'a [zipeek_db::sentence_bank::SentenceRecord]>,
    pub seed: u64,
    pub translation_direction: &'a str,
    pub translation_ordinal: usize,
    pub transformation_pattern: GrammarSelection,
    pub matching_pairs: Option<u8>,
    pub narrative: NarrativeSettings,
    pub narrative_patterns: GrammarSelection,
    pub image_options: ImageVocabularyOptions,
    pub phrase_options: zipeek_exercises::phrase_builder::PhraseOptions,
}

pub struct GenerationServices<'a> {
    pub practice: &'a PracticeRepository,
    pub courses: &'a MaterialRepository,
    pub preferences: &'a PreferencesService,
    pub image: &'a ImageService,
    pub ai_client: &'a AiRuntime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenerationKind {
    Matching,
    StoryBuilder,
    ReadingComprehension,
    ConversationPractice,
    DialogueResponse,
    SentenceTranslation,
    PhraseBuilder,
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
            "dialogue-response" => Ok(Self::DialogueResponse),
            "sentence-transformation" => Ok(Self::SentenceTransformation),
            "sentence-translation" => Ok(Self::SentenceTranslation),
            "phrase-builder" => Ok(Self::PhraseBuilder),
            "image-vocabulary" => Ok(Self::ImageVocabulary),
            _ => Err(GenerationError::UnsupportedExercise),
        }
    }
}
