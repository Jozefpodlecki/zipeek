use zipeek_ai_protocol::parse_sentence_for_vocabulary;

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use zipeek_ai_protocol::{Sentence, SentenceVocabulary, matching::validate_matching_words};
use zipeek_exercises::translation::TranslationDirection;
use zipeek_exercises::{
    ai_narrative::{ConversationPractice, ReadingComprehension, StoryBuilder},
    local_quiz::QuizWord,
};
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GeneratedImageChoice {
    pub id: i32,
    pub hanzi: String,
    pub english: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum GeneratedInstance {
    Matching {
        words: Vec<QuizWord>,
    },
    StoryBuilder {
        content: StoryBuilder,
    },
    ReadingComprehension {
        content: ReadingComprehension,
    },
    ConversationPractice {
        content: ConversationPractice,
    },
    SentenceTranslation {
        sentence: Sentence,
    },
    ImageVocabulary {
        choices: Vec<GeneratedImageChoice>,
        correct_ids: BTreeSet<i32>,
        grid_size: u8,
        image_url: String,
        scene: String,
    },
}

impl GeneratedInstance {
    pub fn decode(raw: &str, exercise_id: &str) -> Result<Self, String> {
        if raw.len() > 262_144 {
            return Err("Generated exercise exceeds the storage limit".to_owned());
        }
        let instance: Self = serde_json::from_str(raw)
            .map_err(|_| "Generated exercise has an invalid structure".to_owned())?;
        match (&instance, exercise_id) {
            (Self::StoryBuilder { content }, "story-builder") => {
                content
                    .validate(content.sentences.len() as u8)
                    .map_err(str::to_owned)?;
            }
            (Self::ReadingComprehension { content }, "reading-comprehension") => {
                content
                    .validate(content.sentences.len() as u8)
                    .map_err(str::to_owned)?;
            }
            (Self::ConversationPractice { content }, "conversation-practice") => {
                content
                    .validate(content.turns.len() as u8)
                    .map_err(str::to_owned)?;
            }
            (Self::Matching { words }, "matching") => {
                validate_matching_words(words)?;
            }
            (Self::SentenceTranslation { sentence }, "sentence-translation") => {
                let vocabulary = SentenceVocabulary::new(
                    "Saved exercise".to_owned(),
                    sentence.target_words.clone(),
                )?;
                let direction = TranslationDirection::from_code(&sentence.direction)
                    .ok_or("Generated sentence has an invalid direction")?;
                let pair = serde_json::json!({
                    "chinese": sentence.chinese.clone(),
                    "english": sentence.english.clone(),
                });
                let expected = parse_sentence_for_vocabulary(
                    &pair.to_string(),
                    &vocabulary,
                    direction,
                )?;
                if *sentence != expected {
                    return Err(
                        "Saved translation tiles differ from the validated sentence".to_owned()
                    );
                }
            }
            (
                Self::ImageVocabulary {
                    choices,
                    correct_ids,
                    grid_size,
                    image_url,
                    scene,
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
                    || image_url.len() > 2048
                    || !(image_url.starts_with("http://")
                        || image_url.starts_with("https://")
                        || (image_url.starts_with("blob:")
                            && (image_url.starts_with("blob:http://tauri.localhost/")
                                || image_url.starts_with("blob:http://localhost:1421/")
                                || image_url.starts_with("blob:tauri://localhost/"))))
                    || image_url.chars().any(char::is_whitespace)
                    || image_url.contains('@')
                    || image_url.contains('#')
                    || image_url.contains('\\')
                    || (!image_url.starts_with("blob:")
                        && image_url.split_once("://").is_some_and(|(_, rest)| {
                            let authority = rest.split('/').next().unwrap_or_default();
                            authority.is_empty() || authority.starts_with(':')
                        }))
                    || (!image_url.starts_with("blob:")
                        && image_url
                            .split_once("://")
                            .is_none_or(|(_, authority_and_path)| {
                                authority_and_path.is_empty()
                                    || authority_and_path.starts_with('/')
                                    || authority_and_path.starts_with('?')
                            }))
                {
                    return Err("Generated picture contains invalid question data".to_owned());
                }
            }
            _ => return Err("Generated content belongs to another exercise type".to_owned()),
        }
        Ok(instance)
    }
}
