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
        "story_builder" => Some(GenerationFormat::StoryBuilder),
        "story_sentences" => Some(GenerationFormat::StorySentences),
        "reading_comprehension" => Some(GenerationFormat::ReadingComprehension),
        "conversation_practice" => Some(GenerationFormat::ConversationPractice),
        "dialogue_response" => Some(GenerationFormat::DialogueResponse),
        _ => None,
    }
}

pub(super) fn schema_name(format: &GenerationFormat) -> &str {
    match format {
        GenerationFormat::Text => "text",
        GenerationFormat::JsonSchema { name, .. } => name,
        GenerationFormat::ImageScene => "image_scene",
        GenerationFormat::SentenceTransformation => "sentence_transformation",
        GenerationFormat::SentencePair => "sentence_pair",
        GenerationFormat::TranslationEvaluation => "translation_evaluation",
        GenerationFormat::StoryBuilder => "story_builder",
        GenerationFormat::StorySentences => "story_sentences",
        GenerationFormat::ReadingComprehension => "reading_comprehension",
        GenerationFormat::ConversationPractice => "conversation_practice",
        GenerationFormat::DialogueResponse => "dialogue_response",
    }
}

#[cfg(test)]
pub(super) fn matches_schema(value: &Value, schema: &Value) -> bool {
    schema_violation(value, schema, "$").is_none()
}

pub(super) fn schema_violation(value: &Value, schema: &Value, path: &str) -> Option<String> {
    let invalid = |reason: &str| Some(format!("{path}: {reason}"));
    match schema.get("type").and_then(Value::as_str) {
        Some("string") => {
            let Some(text) = value.as_str() else {
                return invalid("expected string");
            };
            if schema
                .get("enum")
                .and_then(Value::as_array)
                .is_some_and(|values| !values.iter().any(|v| v.as_str() == Some(text)))
            {
                return invalid("unexpected enum value");
            }
        }
        Some("boolean") if value.is_boolean() => {}
        Some("integer") if value.as_i64().is_some_and(|v| v >= 0) => {}
        Some("array") => {
            let Some(values) = value.as_array() else {
                return invalid("expected array");
            };
            let minimum = schema.get("minItems").and_then(Value::as_u64).unwrap_or(0);
            let maximum = schema
                .get("maxItems")
                .and_then(Value::as_u64)
                .unwrap_or(u64::MAX);
            if !(minimum..=maximum).contains(&(values.len() as u64)) {
                return invalid("array length outside schema bounds");
            }
            let Some(item) = schema.get("items") else {
                return invalid("missing item schema");
            };
            for (index, value) in values.iter().enumerate() {
                if let Some(error) = schema_violation(value, item, &format!("{path}[{index}]")) {
                    return Some(error);
                }
            }
        }
        Some("object") => {
            let Some(fields) = schema.get("properties").and_then(Value::as_object) else {
                return invalid("missing property schema");
            };
            let Some(object) = value.as_object() else {
                return invalid("expected object");
            };
            for (key, field) in fields {
                let child = format!("{path}.{key}");
                let Some(value) = object.get(key) else {
                    return Some(format!("{child}: missing required property"));
                };
                if let Some(error) = schema_violation(value, field, &child) {
                    return Some(error);
                }
            }
            if object.len() != fields.len() {
                return invalid("unexpected additional property");
            }
        }
        _ => return invalid("value does not match schema type"),
    }
    None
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
