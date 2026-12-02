use super::*;
use super::translation::configured_translation_direction;
use zipeek_exercises::translation::TranslationDirection;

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


#[cfg(test)]
mod generated_matching_tests {
    use super::*;
    use zipeek_ai_protocol::matching::parse_generated_matching;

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
    use zipeek_exercises::ai_narrative::{ConversationPractice, ReadingComprehension, StoryBuilder};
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
                sentence_pinyin: ["tā xǐ huān kàn shū", "dì jù", "dì jù", "wǒ měi tiān xué xí", "dì jù"].map(str::to_owned).to_vec(),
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
            sentence_pinyin: vec![String::new(); 10],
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
            speaker_pinyin: String::new(),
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

#[test]
fn generation_kinds_reject_unregistered_exercises() {
    use super::request::GenerationKind;

    assert!(matches!(GenerationKind::try_from("matching"), Ok(GenerationKind::Matching)));
    assert!(matches!(GenerationKind::try_from("story-builder"), Ok(GenerationKind::StoryBuilder)));
    assert!(GenerationKind::try_from("unknown").is_err());
}

#[test]
fn saved_translation_with_pinyin_preserves_validated_tiles() {
    let vocabulary = zipeek_ai_protocol::SentenceVocabulary::new(
        "Daily life".to_owned(),
        vec!["猫".to_owned()],
    )
    .unwrap();
    let pair = serde_json::json!({
        "chinese": "我喜欢猫。",
        "english": "I like cats.",
        "pinyin": "Wǒ xǐhuān māo."
    });
    let sentence = zipeek_ai_protocol::parse_sentence_for_vocabulary(
        &pair.to_string(),
        &vocabulary,
        TranslationDirection::ChineseToEnglish,
    )
    .unwrap();
    let serialized = serde_json::to_string(&GeneratedInstance::SentenceTranslation {
        sentence: sentence.clone(),
    })
    .unwrap();
    assert!(GeneratedInstance::decode(&serialized, "sentence-translation").is_ok());

    let mut altered = sentence;
    altered.word_bank[0] = "incorrect".to_owned();
    let invalid = serde_json::to_string(&GeneratedInstance::SentenceTranslation {
        sentence: altered,
    })
    .unwrap();
    assert!(matches!(
        GeneratedInstance::decode(&invalid, "sentence-translation"),
        Err(super::super::models::GeneratedInstanceError::TranslationTilesMismatch)
    ));
}

#[test]
fn generated_instance_errors_preserve_validation_category() {
    use super::super::models::GeneratedInstanceError;

    assert!(matches!(
        GeneratedInstance::decode(&"x".repeat(262_145), "matching"),
        Err(GeneratedInstanceError::TooLarge)
    ));
    assert!(matches!(
        GeneratedInstance::decode("{", "matching"),
        Err(GeneratedInstanceError::InvalidStructure(_))
    ));
    assert!(matches!(
        GeneratedInstance::decode(r#"{"kind":"matching","words":[]}"#, "sentence-translation"),
        Err(GeneratedInstanceError::ExerciseTypeMismatch)
    ));
    assert!(matches!(
        GeneratedInstance::decode(r#"{"kind":"matching","words":[]}"#, "matching"),
        Err(GeneratedInstanceError::InvalidMatching(_))
    ));
}
