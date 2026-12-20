use serde::{Deserialize, Serialize};
use serde_json::{Error as SerdeJsonError, from_str, json};
use std::collections::BTreeSet;
use thiserror::Error;
use zipeek_ai_protocol::*;
use zipeek_exercises::ai_narrative::*;
use zipeek_exercises::phrase_builder::PhraseChallenge;
use zipeek_exercises::sentence_transformation::{GeneratedTransformation, GrammarTarget};
use zipeek_exercises::translation::TranslationDirection;

use super::image_source::deserialize_image_source;
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GeneratedImageChoice {
    pub id: i32,
    pub hanzi: String,
    pub english: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assessed: Option<zipeek_exercises::image_questions::AssessedVisual>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum GeneratedInstance {
    StoryBuilder {
        content: StoryBuilder,
    },
    ReadingComprehension {
        content: ReadingComprehension,
    },
    ConversationPractice {
        content: ConversationPractice,
    },
    DialogueResponse {
        content: DialogueResponse,
    },
    SentenceTransformation {
        target: GrammarTarget,
        content: GeneratedTransformation,
    },
    SentenceBuilder {
        content: zipeek_exercises::sentence_builder::BuilderChallenge,
    },
    SentenceTranslation {
        sentence: Sentence,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        contextual_scene: Option<ContextualScene>,
    },
    PhraseBuilder {
        content: PhraseChallenge,
    },
    ImageVocabulary {
        choices: Vec<GeneratedImageChoice>,
        correct_ids: BTreeSet<i32>,
        grid_size: u8,
        #[serde(alias = "image_url", deserialize_with = "deserialize_image_source")]
        image: ImageSource,
        scene: String,
    },
}

#[derive(Debug, Error)]
pub enum GeneratedInstanceError {
    #[error("Generated exercise exceeds the storage limit")]
    TooLarge,
    #[error("Generated exercise has an invalid structure")]
    InvalidStructure(#[source] SerdeJsonError),
    #[error("Generated narrative is invalid: {0}")]
    InvalidNarrative(String),
    #[error("Generated sentence vocabulary is invalid: {0}")]
    InvalidVocabulary(String),
    #[error("Generated sentence has an invalid direction")]
    InvalidDirection,
    #[error("Generated sentence is invalid: {0}")]
    InvalidSentence(String),
    #[error("Saved translation tiles differ from the validated sentence")]
    TranslationTilesMismatch,
    #[error("Generated picture contains invalid question data")]
    InvalidPicture,
    #[error("Generated content belongs to another exercise type")]
    ExerciseTypeMismatch,
}

impl GeneratedInstance {
    pub fn decode(raw: &str, exercise_id: &str) -> Result<Self, GeneratedInstanceError> {
        if raw.len() > 262_144 {
            return Err(GeneratedInstanceError::TooLarge);
        }
        let mut instance: Self =
            from_str(raw).map_err(GeneratedInstanceError::InvalidStructure)?;

        if let Self::SentenceTranslation {
            contextual_scene, ..
        } = &mut instance
        {
            if contextual_scene
                .as_ref()
                .is_some_and(|scene| !scene.valid())
            {
                *contextual_scene = None;
            }
        }
        match (&instance, exercise_id) {
            (Self::StoryBuilder { content }, "story-builder") => {
                content.validate_playable().map_err(|message| {
                    GeneratedInstanceError::InvalidNarrative(message.to_owned())
                })?;
            }
            (Self::ReadingComprehension { content }, "reading-comprehension") => {
                content.validate_playable().map_err(|message| {
                    GeneratedInstanceError::InvalidNarrative(message.to_owned())
                })?;
            }
            (Self::DialogueResponse { content }, "dialogue-response") => {
                content.validate_playable().map_err(|message| {
                    GeneratedInstanceError::InvalidNarrative(message.to_owned())
                })?;
            }
            (Self::ConversationPractice { content }, "conversation-practice") => {
                content.validate_playable().map_err(|message| {
                    GeneratedInstanceError::InvalidNarrative(message.to_owned())
                })?;
            }
            (Self::SentenceTransformation { content, target }, "sentence-transformation") => {
                target
                    .validate(content)
                    .map_err(GeneratedInstanceError::InvalidSentence)?;
            }
            (Self::PhraseBuilder { content }, "phrase-builder") => {
                content
                    .validate()
                    .map_err(|error| GeneratedInstanceError::InvalidSentence(error.to_owned()))?;
            }
            (Self::SentenceBuilder { content }, "sentence-builder") => {
                content.validate_prepared().map_err(|error| GeneratedInstanceError::InvalidSentence(format!("{error:?}")))?;
            }
            (Self::SentenceTranslation { sentence, .. }, "sentence-translation") => {
                let vocabulary = SentenceVocabulary::new(
                    "Saved exercise".to_owned(),
                    sentence.target_words.clone(),
                )
                .map_err(GeneratedInstanceError::InvalidVocabulary)?;
                let direction = TranslationDirection::from_code(&sentence.direction)
                    .ok_or(GeneratedInstanceError::InvalidDirection)?;
                let pair = json!({
                    "chinese": sentence.chinese.clone(),
                    "english": sentence.english.clone(),
                });
                let mut expected =
                    parse_sentence_for_vocabulary(&pair.to_string(), &vocabulary, direction)
                        .map_err(GeneratedInstanceError::InvalidSentence)?;
                if sentence.pinyin.trim() != sentence.pinyin
                    || sentence.pinyin.chars().count() > 840
                    || sentence.pinyin.chars().any(char::is_control)
                {
                    return Err(GeneratedInstanceError::InvalidSentence(
                        "Invalid saved pronunciation".to_owned(),
                    ));
                }
                expected.pinyin.clone_from(&sentence.pinyin);
                if *sentence != expected {
                    return Err(GeneratedInstanceError::TranslationTilesMismatch);
                }
            }
            (
                Self::ImageVocabulary {
                    choices,
                    correct_ids,
                    grid_size,
                    scene,
                    ..
                },
                "image-vocabulary",
            ) => {
                let ids = choices
                    .iter()
                    .map(|choice| choice.id)
                    .collect::<BTreeSet<_>>();
                if !matches!(*grid_size, 2..=4)
                    || choices.len() != usize::from(*grid_size).pow(2)
                    || ids.len() != choices.len()
                    || correct_ids.is_empty()
                    || correct_ids.len() > 8
                    || correct_ids.len() >= choices.len()
                    || !correct_ids.is_subset(&ids)
                    || choices.iter().any(|choice| {
                        choice.id <= 0
                            || choice.hanzi.trim().is_empty()
                            || choice.hanzi.chars().count() > 36
                            || choice.english.trim().is_empty()
                            || choice.english.chars().count() > 160
                    })
                    || scene.trim().is_empty()
                    || scene.chars().count() > 400
                    || scene.contains('\0')
                    || choices
                        .iter()
                        .any(|choice| choice.hanzi.contains('\0') || choice.english.contains('\0'))
                {
                    return Err(GeneratedInstanceError::InvalidPicture);
                }
            }
            _ => return Err(GeneratedInstanceError::ExerciseTypeMismatch),
        }
        Ok(instance)
    }
}
