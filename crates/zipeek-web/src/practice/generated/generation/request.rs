use std::collections::HashMap;
use zipeek_application::practice::GrammarSelection;
use zipeek_db::sentence_bank::SentenceRecord;
use zipeek_exercises::phrase_builder::PhraseOptions;

use zipeek_application::practice::GenerationError;

use zipeek_exercises::{ai_narrative::NarrativeSettings, image_questions::ImageVocabularyOptions};
use zipeek_services::image::ImageService;

use crate::courses::MaterialRepository;
use crate::platform::ai::AiRuntime;
use zipeek_services::practice::PracticeRepository;
use crate::settings::PreferencesService;

#[derive(Clone)]
pub struct GenerationRequest<'a> {
    pub exercise_id: &'a str,
    pub vocabulary: &'a HashMap<String, String>,
    pub saved_sentences: Option<&'a [SentenceRecord]>,
    pub seed: u64,
    pub translation_direction: &'a str,
    pub translation_ordinal: usize,
    pub transformation_pattern: GrammarSelection,
    pub narrative: NarrativeSettings,
    pub narrative_patterns: GrammarSelection,
    pub image_options: ImageVocabularyOptions,
    pub phrase_options: PhraseOptions,
}

#[derive(Clone, Copy)]
pub struct GenerationServices<'a> {
    pub practice: &'a PracticeRepository,
    pub courses: &'a MaterialRepository,
    pub preferences: &'a PreferencesService,
    pub image: &'a ImageService,
    pub ai_client: &'a AiRuntime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenerationKind {
    StoryBuilder,
    ReadingComprehension,
    ConversationPractice,
    DialogueResponse,
    SentenceTranslation,
    SentenceBuilder,
    PhraseBuilder,
    SentenceTransformation,
    ImageVocabulary,
}

impl TryFrom<&str> for GenerationKind {
    type Error = GenerationError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "story-builder" => Ok(Self::StoryBuilder),
            "reading-comprehension" => Ok(Self::ReadingComprehension),
            "conversation-practice" => Ok(Self::ConversationPractice),
            "dialogue-response" => Ok(Self::DialogueResponse),
            "sentence-transformation" => Ok(Self::SentenceTransformation),
            "sentence-builder" => Ok(Self::SentenceBuilder),
            "sentence-translation" => Ok(Self::SentenceTranslation),
            "phrase-builder" => Ok(Self::PhraseBuilder),
            "image-vocabulary" => Ok(Self::ImageVocabulary),
            _ => Err(GenerationError::UnsupportedExercise),
        }
    }
}
