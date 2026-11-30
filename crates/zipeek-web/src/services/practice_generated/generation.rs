use zipeek_ai_protocol::image_scene::messages as image_scene_messages;
use zipeek_ai_protocol::image_scene::validate_scene;

use web_sys::console::info_1;
use zipeek_ai_protocol::generation_messages_for_vocabulary;
use zipeek_ai_protocol::parse_sentence_for_vocabulary;

use zipeek_ai_protocol::structured_schema::matching as matching_schema;
use zipeek_exercises::sentence_transformation::item_for_seed;
use zipeek_ai_protocol::structured_schema::story_sentences;
use zipeek_ai_protocol::structured_schema::reading_draft;
use zipeek_ai_protocol::structured_schema::conversation_draft;

use crate::services::ai::AiRuntime;
use zipeek_ai_protocol::prompts::conversation_practice::ConversationDraft;
use zipeek_ai_protocol::prompts::conversation_practice::ConversationPlan;
use zipeek_ai_protocol::prompts::reading_comprehension::ReadingDraft;
use zipeek_ai_protocol::prompts::reading_comprehension::ReadingPlan;
use zipeek_ai_protocol::prompts::story_builder::StoryPlan;
use zipeek_ai_protocol::prompts::story_builder::StorySentences;
use zipeek_exercises::image_questions::ImageVocabularyOptions;
use zipeek_services::image::ImageService;

use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use crate::preferences::PreferencesService;
use zipeek_ai_protocol::{
    Sentence, SentenceVocabulary,
    matching::{parse_generated_matching, validate_matching_words},
};
use zipeek_core::Word;
use zipeek_exercises::ai_narrative::{
    ConversationPractice, NarrativeSettings, ReadingComprehension, StoryBuilder,
};
use zipeek_exercises::{
    image_questions::{
        ImageQuestionMode, candidates_from_dictionary, prepare as prepare_image_question,
    },
    local_quiz::QuizWord,
    translation::TranslationDirection,
};

use super::{GeneratedImageChoice, GeneratedInstance};
use crate::services::image_generation;
use crate::{services::database::WordQueryService, pages::practice::vocabulary_exercises::load_words};

fn sentence_vocabulary(words: &[Word], seed: u64) -> Result<SentenceVocabulary, String> {
    let mut usable = words
        .iter()
        .filter(|word| {
            word.english
                .as_ref()
                .is_some_and(|meaning| !meaning.trim().is_empty())
        })
        .map(|word| (word.id.as_i32(), word.simplified.clone()))
        .collect::<Vec<_>>();
    usable.sort_by_key(|(id, _)| *id);
    if usable.is_empty() {
        return Err("The selected vocabulary contains no sentence candidates".to_owned());
    }
    SentenceVocabulary::new(
        "Practice selection".to_owned(),
        usable.into_iter().map(|(_, word)| word),
    )
    .map(|set| set.sampled(seed))
}

fn configured_translation_direction(
    selected: &str,
    ordinal: usize,
) -> Result<TranslationDirection, String> {
    match selected {
        "zh-to-en" => Ok(TranslationDirection::ChineseToEnglish),
        "en-to-zh" => Ok(TranslationDirection::EnglishToChinese),
        "mixed" if ordinal.is_multiple_of(2) => Ok(TranslationDirection::ChineseToEnglish),
        "mixed" => Ok(TranslationDirection::EnglishToChinese),
        _ => Err("Invalid saved translation direction".to_owned()),
    }
}

pub(crate) struct GenerationRequest<'a> {
    pub exercise_id: &'a str,
    pub vocabulary: &'a HashMap<String, String>,
    pub seed: u64,
    pub translation_direction: &'a str,
    pub translation_ordinal: usize,
    pub matching_pairs: Option<u8>,
    pub narrative: NarrativeSettings,
    pub image_options: ImageVocabularyOptions,
}

pub(crate) struct GenerationServices<'a> {
    pub word_queries: &'a WordQueryService,
    pub preferences: &'a PreferencesService,
    pub image: &'a ImageService,
    pub ai_client: &'a AiRuntime,
}

pub(crate) async fn prepare(
    request: GenerationRequest<'_>,
    services: GenerationServices<'_>,
) -> Result<String, String> {
    let GenerationRequest {
        exercise_id,
        vocabulary,
        seed,
        translation_direction,
        translation_ordinal,
        matching_pairs,
        narrative,
        image_options,
    } = request;
    let GenerationServices {
        word_queries,
        preferences,
        image,
        ai_client,
    } = services;
    let config = ai_client.configuration();
    if config.model.trim().is_empty() {
        return Err("Select an AI model in Settings before preparing this exercise".to_owned());
    }
    let generated = match exercise_id {
        "matching" => {
            let count = usize::from(matching_pairs.ok_or("Missing Matching pair count")?);
            if !(2..=7).contains(&count) {
                return Err("Matching requires 2 to 7 pairs".to_owned());
            }
            let raw = ai_client.complete_exercise_json(&config.url, &config.model, vec![
                serde_json::json!({"role":"system", "content":"Generate accurate educational Mandarin vocabulary. Return only a JSON object with a words array, no Markdown. Each item must have exactly hanzi, pinyin with tone marks, and a concise English meaning. All meanings and words must be unique. Never include IDs or additional fields."}),
                serde_json::json!({"role":"user", "content": format!("Create exactly {count} distinct beginner Mandarin vocabulary pairs, each 1 to 6 Chinese characters. The JSON format is an object with one words array and each word contains exactly hanzi, pinyin and meaning fields. No extra text.")}),
            ], "matching", matching_schema(), 768).await?;
            GeneratedInstance::Matching {
                words: parse_generated_matching(&raw, count)?,
            }
        }
        "story-builder" | "reading-comprehension" | "conversation-practice" => {
            narrative.validate().map_err(str::to_owned)?;
            let words = load_words(word_queries, vocabulary, false).await?;
            let bank = sentence_vocabulary(&words, seed)?;
            let vocabulary_words = bank.vocabulary.iter().take(18).cloned().collect::<Vec<_>>();
            let count = if exercise_id == "conversation-practice" {
                narrative.dialogue_turns
            } else {
                narrative.passage_sentences
            };
            let grammar_focus = item_for_seed(
                0,
                narrative.grammar_pattern_index,
            )
            .filter(|_| narrative.grammar_pattern_index != 0)
            .map(|item| item.target_structure)
            .unwrap_or("natural HSK-level grammar");
            let story_plan = if exercise_id == "story-builder" {
                Some(StoryPlan::new(count, &vocabulary_words)?)
            } else {
                None
            };
            let reading_plan = if exercise_id == "reading-comprehension" {
                Some(ReadingPlan::new(count, &vocabulary_words, seed)?)
            } else {
                None
            };
            let conversation_plan = if exercise_id == "conversation-practice" {
                Some(ConversationPlan::new(count, &vocabulary_words, seed)?)
            } else {
                None
            };
            let messages = if let Some(plan) = &story_plan {
                plan.messages(grammar_focus)
            } else if let Some(plan) = &reading_plan {
                plan.messages(grammar_focus)
            } else {
                conversation_plan
                    .as_ref()
                    .expect("conversation plan")
                    .messages(grammar_focus)
            };
            let raw = ai_client
                .complete_exercise_json(
                    &config.url,
                    &config.model,
                    messages,
                    match exercise_id {
                        "story-builder" => "story_sentences",
                        "reading-comprehension" => "reading_comprehension",
                        _ => "conversation_practice",
                    },
                    match exercise_id {
                        "story-builder" => story_sentences(),
                        "reading-comprehension" => {
                            reading_draft()
                        }
                        _ => conversation_draft(),
                    },
                    2048,
                )
                .await?;
            if raw.len() > 262_144 {
                return Err("AI passage exceeds the allowed response size".to_owned());
            }
            match exercise_id {
                "story-builder" => {
                    let sentences: StorySentences = serde_json::from_str(&raw)
                        .map_err(|_| "Invalid AI story sentences JSON")?;
                    let content = story_plan.expect("story plan").build(sentences)?;
                    GeneratedInstance::StoryBuilder { content }
                }
                "reading-comprehension" => {
                    let draft: ReadingDraft =
                        serde_json::from_str(&raw).map_err(|_| "Invalid AI reading JSON")?;
                    let content = reading_plan.expect("reading plan").build(draft)?;
                    GeneratedInstance::ReadingComprehension { content }
                }
                _ => {
                    let draft: ConversationDraft =
                        serde_json::from_str(&raw).map_err(|_| "Invalid AI dialogue JSON")?;
                    let content = conversation_plan.expect("conversation plan").build(draft)?;
                    GeneratedInstance::ConversationPractice { content }
                }
            }
        }
        "sentence-translation" => {
            let words = load_words(word_queries, vocabulary, false).await?;
            let set = sentence_vocabulary(&words, seed)?;
            let direction =
                configured_translation_direction(translation_direction, translation_ordinal)?;
            let raw = ai_client
                .complete(
                    &config.url,
                    &config.model,
                    generation_messages_for_vocabulary(&set, direction),
                )
                .await?;
            let sentence =
                parse_sentence_for_vocabulary(&raw, &set, direction)?;
            GeneratedInstance::SentenceTranslation { sentence }
        }
        "image-vocabulary" => {
            let words = load_words(word_queries, vocabulary, false).await?;
            let candidates = candidates_from_dictionary(&words);
            info_1(
                &format!(
                    "[ai.scene] eligible_visual_words={} requested_choices={} depicted_subjects={}",
                    candidates.len(),
                    image_options.choice_count(),
                    image_options.correct_count
                )
                .into(),
            );
            let mut generated = None;
            let mut last_error = None;
            for attempt in 0..3_u64 {
                let attempt_seed = seed.wrapping_add(attempt.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                let question = prepare_image_question(
                    &candidates,
                    ImageQuestionMode::Grid(image_options),
                    attempt_seed,
                )
                .map_err(|error| error.to_string())?;
                let messages = image_scene_messages(&question);
                let scene_raw = ai_client
                    .complete_scene(&config.url, &config.model, messages)
                    .await?;
                match validate_scene(&question, &scene_raw) {
                    Ok((scene, prompt)) => {
                        info_1(
                            &format!(
                                "[ai.scene] validated attempt={} contract=scene_lines subjects={}",
                                attempt + 1,
                                question.correct_ids.len()
                            )
                            .into(),
                        );
                        generated = Some((question, scene, prompt));
                        break;
                    }
                    Err(error) => {
                        ai_client.log_scene_validation(
                            (attempt + 1) as u8,
                            &scene_raw,
                            error.category(),
                        );
                        let can_retry = error.retriable();
                        last_error = Some(error);
                        if !can_retry {
                            break;
                        }
                    }
                }
            }
            let (question, scene, prompt) = generated.ok_or_else(|| {
                last_error.map_or_else(
                    || "AI image scene could not be prepared".to_owned(),
                    |error| format!("AI scene failed validation after up to three candidate selections: {error}"),
                )
            })?;
            let image_server = preferences.image_server_url();
            let image_url = image_generation::generate(image, &image_server, &prompt).await?;
            GeneratedInstance::ImageVocabulary {
                choices: question
                    .options
                    .into_iter()
                    .map(|choice| GeneratedImageChoice {
                        id: choice.id,
                        hanzi: choice.hanzi,
                        english: choice.english,
                    })
                    .collect(),
                correct_ids: question.correct_ids,
                grid_size: image_options.grid_size,
                image_url,
                scene,
            }
        }
        _ => return Err("No generator is registered for this exercise".to_owned()),
    };
    let raw = serde_json::to_string(&generated).map_err(|error| error.to_string())?;
    GeneratedInstance::decode(&raw, exercise_id)?;
    Ok(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_translation_direction_controls_each_generated_question() {
        for ordinal in 0..10 {
            assert_eq!(
                configured_translation_direction("zh-to-en", ordinal),
                Ok(TranslationDirection::ChineseToEnglish),
            );
            assert_eq!(
                configured_translation_direction("en-to-zh", ordinal),
                Ok(TranslationDirection::EnglishToChinese),
            );
            assert_eq!(
                configured_translation_direction("mixed", ordinal),
                Ok(if ordinal % 2 == 0 {
                    TranslationDirection::ChineseToEnglish
                } else {
                    TranslationDirection::EnglishToChinese
                }),
            );
        }
        assert!(configured_translation_direction("invalid", 0).is_err());
    }

    #[test]
    fn generated_instances_reject_wrong_exercise_types_and_untrusted_urls() {
        let value = serde_json::json!({
            "kind": "image_vocabulary",
            "choices": [
                {"id":1,"hanzi":"猫","english":"cat"},
                {"id":2,"hanzi":"狗","english":"dog"},
                {"id":3,"hanzi":"花","english":"flower"},
                {"id":4,"hanzi":"树","english":"tree"}
            ],
            "correct_ids": [1],
            "grid_size": 2,
            "image_url":"javascript:alert(1)",
            "scene":"A cat in a garden"
        });
        let raw = value.to_string();
        assert!(GeneratedInstance::decode(&raw, "image-vocabulary").is_err());
        let safe = raw.replace(
            "javascript:alert(1)",
            "http://localhost:1431/v1/images/test",
        );
        assert!(GeneratedInstance::decode(&safe, "image-vocabulary").is_ok());
        assert!(GeneratedInstance::decode(&safe, "sentence-translation").is_err());
        for unsafe_url in [
            "http://",
            "https://user:pass@host/image",
            "https:///image",
            "https://host/image#fragment",
            "https://:443/image",
            "https://host\\evil/image",
        ] {
            let invalid = safe.replace("http://localhost:1431/v1/images/test", unsafe_url);
            assert!(GeneratedInstance::decode(&invalid, "image-vocabulary").is_err());
        }
    }
    #[test]
    fn generated_image_grids_require_exact_choice_counts() {
        for size in [2_u8, 3, 4] {
            let count = usize::from(size).pow(2);
            let choices = (1..=count)
                .map(|id| {
                    serde_json::json!({
                        "id": id,
                        "hanzi": format!("字{id}"),
                        "english": format!("object {id}"),
                    })
                })
                .collect::<Vec<_>>();
            let value = serde_json::json!({
                "kind": "image_vocabulary",
                "grid_size": size,
                "choices": choices,
                "correct_ids": [1, 2],
                "image_url": "http://localhost:1431/v1/images/test",
                "scene": "Two objects on a table",
            });
            assert!(GeneratedInstance::decode(&value.to_string(), "image-vocabulary").is_ok());
            let mut invalid = value;
            invalid["choices"].as_array_mut().unwrap().pop();
            assert!(GeneratedInstance::decode(&invalid.to_string(), "image-vocabulary").is_err());
        }
    }

    #[test]
    fn generated_instances_limit_size_before_parsing() {
        let oversized = " ".repeat(262_145);
        assert!(GeneratedInstance::decode(&oversized, "image-vocabulary").is_err());
        assert!(GeneratedInstance::decode("{}", "unknown").is_err());
    }

    #[test]
    fn generated_picture_rejects_nul_characters_in_presented_content() {
        let example = serde_json::json!({
            "kind": "image_vocabulary",
            "choices": [
                {"id": 1, "hanzi": "猫", "english": "cat"},
                {"id": 2, "hanzi": "狗", "english": "dog"},
                {"id": 3, "hanzi": "花", "english": "flower"},
                {"id": 4, "hanzi": "树", "english": "tree"}
            ],
            "correct_ids": [1],
            "grid_size": 2,
            "image_url": "http://localhost:1431/v1/images/test",
            "scene": "A cat in a garden"
        });
        assert!(GeneratedInstance::decode(&example.to_string(), "image-vocabulary").is_ok());
        let mut bad = example.clone();
        bad["scene"] = serde_json::json!("A cat\0hidden");
        assert!(GeneratedInstance::decode(&bad.to_string(), "image-vocabulary").is_err());
        bad = example;
        bad["choices"][0]["english"] = serde_json::json!("cat\0hidden");
        assert!(GeneratedInstance::decode(&bad.to_string(), "image-vocabulary").is_err());
    }
}

#[cfg(test)]
mod generated_matching_tests {
    use super::*;

    #[test]
    fn ai_matching_pairs_are_strictly_validated_and_persistable() {
        let raw = r#"{"words":[{"hanzi":"你好","pinyin":"nǐ hǎo","meaning":"hello"},{"hanzi":"谢谢","pinyin":"xièxie","meaning":"thank you"}]}"#;
        let words = parse_generated_matching(raw, 2).unwrap();
        let persisted = serde_json::to_string(&GeneratedInstance::Matching {
            words: words.clone(),
        })
        .unwrap();
        assert_eq!(
            GeneratedInstance::decode(&persisted, "matching"),
            Ok(GeneratedInstance::Matching { words })
        );
        assert!(GeneratedInstance::decode(&persisted, "sentence-translation").is_err());
        assert!(parse_generated_matching(raw, 3).is_err());
    }

    #[test]
    fn ai_matching_rejects_untrusted_or_ambiguous_pairs() {
        let invalid = [
            r#"{"words":[{"hanzi":"你好","pinyin":"nǐ hǎo","meaning":"hello"},{"hanzi":"你好","pinyin":"nǐ hǎo","meaning":"greetings"}]}"#,
            r#"{"words":[{"hanzi":"你好","pinyin":"nǐ hǎo","meaning":"hello"},{"hanzi":"谢谢","pinyin":"xièxie","meaning":"HELLO"}]}"#,
            r#"{"words":[{"hanzi":"<script>","pinyin":"bad","meaning":"hello"},{"hanzi":"谢谢","pinyin":"xièxie","meaning":"thanks"}]}"#,
            r#"{"words":[{"hanzi":"你好","pinyin":"nǐ hǎo","meaning":"hello","extra":"no"},{"hanzi":"谢谢","pinyin":"xièxie","meaning":"thanks"}]}"#,
        ];
        for raw in invalid {
            assert!(parse_generated_matching(raw, 2).is_err(), "accepted {raw}");
        }
    }
}

#[cfg(test)]
mod narrative_generation_tests {
    use super::*;
    use zipeek_exercises::ai_narrative::{DialogueTurn, ReadingQuestionType, StoryGap};

    #[test]
    fn saved_story_respects_configured_sentence_length() {
        let mut sentences = (0..5)
            .map(|index| format!("第{index}句。"))
            .collect::<Vec<_>>();
        sentences[0] = "他喜欢____。".to_owned();
        sentences[3] = "我每天____。".to_owned();
        let raw = serde_json::to_string(&GeneratedInstance::StoryBuilder {
            content: StoryBuilder {
                sentences,
                gaps: vec![
                    StoryGap {
                        id: 0,
                        sentence_index: 0,
                        answer: "看书".to_owned(),
                    },
                    StoryGap {
                        id: 1,
                        sentence_index: 3,
                        answer: "学习".to_owned(),
                    },
                ],
                word_bank: vec!["看书".to_owned(), "学习".to_owned(), "工作".to_owned()],
            },
        })
        .unwrap();
        assert!(GeneratedInstance::decode(&raw, "story-builder").is_ok());
        assert!(GeneratedInstance::decode(&raw, "reading-comprehension").is_err());
    }

    #[test]
    fn generated_reading_and_dialogue_reject_invalid_choice_keys() {
        let reading = ReadingComprehension {
            sentences: (0..10).map(|index| format!("第{index}句话。")).collect(),
            question_type: ReadingQuestionType::MainIdea,
            question: "文章的主题是什么？".to_owned(),
            choices: ["学习".to_owned(), "旅行".to_owned(), "工作".to_owned()],
            correct_index: 2,
            explanation: "文章谈到工作。".to_owned(),
        };
        let raw = serde_json::to_string(&GeneratedInstance::ReadingComprehension {
            content: reading.clone(),
        })
        .unwrap();
        assert!(GeneratedInstance::decode(&raw, "reading-comprehension").is_ok());
        let mut invalid = reading;
        invalid.correct_index = 3;
        let raw =
            serde_json::to_string(&GeneratedInstance::ReadingComprehension { content: invalid })
                .unwrap();
        assert!(GeneratedInstance::decode(&raw, "reading-comprehension").is_err());
        let turn = DialogueTurn {
            speaker_text: "您好，今天想买什么？".to_owned(),
            choices: [
                "我要面包".to_owned(),
                "不用了".to_owned(),
                "几点了".to_owned(),
            ],
            correct_index: 0,
        };
        let raw = serde_json::to_string(&GeneratedInstance::ConversationPractice {
            content: ConversationPractice {
                scenario: "面包店".to_owned(),
                turns: vec![turn; 5],
            },
        })
        .unwrap();
        assert!(GeneratedInstance::decode(&raw, "conversation-practice").is_ok());
    }
}
