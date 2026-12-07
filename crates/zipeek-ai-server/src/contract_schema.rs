use serde_json::Value;
use zipeek_ai_core::GenerationFormat;
use zipeek_ai_protocol::{
    evaluation_json_schema, image_scene, sentence_pair_json_schema, structured_schema,
};

pub(super) fn schema_for(format: &GenerationFormat) -> Option<Value> {
    match format {
        GenerationFormat::Text => None,
        GenerationFormat::JsonSchema { schema_json, .. } => {
            let schema: Value = serde_json::from_str(schema_json).ok()?;
            zipeek_ai_protocol::json_schema::validate_schema(&schema).ok()?;
            Some(schema)
        }
        GenerationFormat::ImageScene => Some(image_scene::json_schema()),
        GenerationFormat::SentenceTransformation => {
            Some(structured_schema::sentence_transformation())
        }
        GenerationFormat::SentencePair => Some(sentence_pair_json_schema()),
        GenerationFormat::TranslationEvaluation => Some(evaluation_json_schema()),
        GenerationFormat::Matching => Some(structured_schema::matching()),
        GenerationFormat::StoryBuilder => Some(structured_schema::story_builder()),
        GenerationFormat::StorySentences => Some(structured_schema::story_sentences()),
        GenerationFormat::ReadingComprehension => Some(structured_schema::reading_draft()),
        GenerationFormat::ConversationPractice => Some(structured_schema::conversation_draft()),
        GenerationFormat::DialogueResponse => Some(structured_schema::dialogue_response_draft()),
    }
}

pub(super) fn named_format(name: &str) -> Option<GenerationFormat> {
    match name {
        "image_scene" => Some(GenerationFormat::ImageScene),
        "sentence_transformation" => Some(GenerationFormat::SentenceTransformation),
        "sentence_pair" => Some(GenerationFormat::SentencePair),
        "translation_evaluation" => Some(GenerationFormat::TranslationEvaluation),
        "matching" => Some(GenerationFormat::Matching),
        "story_builder" => Some(GenerationFormat::StoryBuilder),
        "story_sentences" => Some(GenerationFormat::StorySentences),
        "reading_comprehension" => Some(GenerationFormat::ReadingComprehension),
        "conversation_practice" => Some(GenerationFormat::ConversationPractice),
        "dialogue_response" => Some(GenerationFormat::DialogueResponse),
        _ => None,
    }
}

pub(super) fn matches_schema(value: &Value, schema: &Value) -> bool {
    match schema.get("type").and_then(Value::as_str) {
        Some("string") => value.as_str().is_some_and(|s| {
            schema
                .get("enum")
                .and_then(Value::as_array)
                .is_none_or(|values| values.iter().any(|v| v.as_str() == Some(s)))
        }),
        Some("boolean") => value.is_boolean(),
        Some("integer") => value.as_i64().is_some_and(|v| v >= 0),
        Some("array") => value.as_array().is_some_and(|values| {
            let minimum = schema.get("minItems").and_then(Value::as_u64).unwrap_or(0);
            let maximum = schema
                .get("maxItems")
                .and_then(Value::as_u64)
                .unwrap_or(u64::MAX);
            (values.len() as u64) >= minimum
                && (values.len() as u64) <= maximum
                && schema
                    .get("items")
                    .is_some_and(|item| values.iter().all(|value| matches_schema(value, item)))
        }),
        Some("object") => {
            let Some(fields) = schema.get("properties").and_then(Value::as_object) else {
                return false;
            };
            let Some(object) = value.as_object() else {
                return false;
            };
            object.len() == fields.len()
                && fields.iter().all(|(key, field)| {
                    object
                        .get(key)
                        .is_some_and(|value| matches_schema(value, field))
                })
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_structured_format_uses_the_protocol_schema() {
        for (format, expected) in [
            (GenerationFormat::ImageScene, image_scene::json_schema()),
            (GenerationFormat::SentencePair, sentence_pair_json_schema()),
            (
                GenerationFormat::SentenceTransformation,
                structured_schema::sentence_transformation(),
            ),
            (
                GenerationFormat::TranslationEvaluation,
                evaluation_json_schema(),
            ),
            (GenerationFormat::Matching, structured_schema::matching()),
            (
                GenerationFormat::DialogueResponse,
                structured_schema::dialogue_response_draft(),
            ),
            (
                GenerationFormat::StoryBuilder,
                structured_schema::story_builder(),
            ),
            (
                GenerationFormat::StorySentences,
                structured_schema::story_sentences(),
            ),
            (
                GenerationFormat::ReadingComprehension,
                structured_schema::reading_draft(),
            ),
            (
                GenerationFormat::ConversationPractice,
                structured_schema::conversation_draft(),
            ),
        ] {
            assert_eq!(schema_for(&format), Some(expected));
        }
        assert_eq!(schema_for(&GenerationFormat::Text), None);
    }

    #[test]
    fn matching_schema_checks_nested_arrays_and_fields() {
        let schema = schema_for(&GenerationFormat::Matching).unwrap();
        assert!(matches_schema(
            &json!({"words":[{"hanzi":"猫","meaning":"cat"}]}),
            &schema
        ));
        assert!(!matches_schema(
            &json!({"words":[{"hanzi":"猫","pinyin":"māo","meaning":"cat","extra":1}]}),
            &schema
        ));
        assert!(!matches_schema(&json!({"words":"cat"}), &schema));
    }

    #[test]
    fn reading_draft_rejects_extra_distractors_and_invalid_enum() {
        let schema = schema_for(&GenerationFormat::ReadingComprehension).unwrap();
        let valid = json!({
            "sentences": ["今天我们去学校。"],
            "question_type": "circumstances", "question": "什么时候？",
            "correct_answer": "今天", "distractors": ["昨天", "明天"],
            "explanation": "文章说今天。"
        });
        assert!(matches_schema(&valid, &schema));
        let mut invented_reading = valid.clone();
        invented_reading["sentence_pinyin"] = json!(["invented"]);
        assert!(!matches_schema(&invented_reading, &schema));
        let mut extra = valid.clone();
        extra["distractors"] = json!(["昨天", "明天", "后天"]);
        assert!(!matches_schema(&extra, &schema));
        let mut short = valid.clone();
        short["distractors"] = json!(["昨天"]);
        assert!(!matches_schema(&short, &schema));
        let mut wrong = valid;
        wrong["question_type"] = json!("invalid");
        assert!(!matches_schema(&wrong, &schema));
    }
}
