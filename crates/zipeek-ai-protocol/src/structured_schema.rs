use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Map, Value, json};

#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum JsonShape {
    Object(ObjectShape),
    Array(ArrayShape),
    Scalar(ScalarShape),
}

#[derive(Clone, Debug, Serialize)]
pub struct ObjectShape {
    #[serde(rename = "type")]
    kind: &'static str,
    #[serde(rename = "additionalProperties")]
    additional_properties: bool,
    required: Vec<&'static str>,
    properties: BTreeMap<&'static str, JsonShape>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ArrayShape {
    #[serde(rename = "type")]
    kind: &'static str,
    items: Box<JsonShape>,
    #[serde(rename = "minItems", skip_serializing_if = "Option::is_none")]
    min_items: Option<usize>,
    #[serde(rename = "maxItems", skip_serializing_if = "Option::is_none")]
    max_items: Option<usize>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ScalarShape {
    #[serde(rename = "type")]
    kind: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty", rename = "enum")]
    choices: Vec<&'static str>,
}

impl JsonShape {
    pub fn string() -> Self {
        Self::Scalar(ScalarShape {
            kind: "string",
            choices: Vec::new(),
        })
    }

    pub fn boolean() -> Self {
        Self::Scalar(ScalarShape {
            kind: "boolean",
            choices: Vec::new(),
        })
    }

    pub fn integer() -> Self {
        Self::Scalar(ScalarShape {
            kind: "integer",
            choices: Vec::new(),
        })
    }

    pub fn choice(values: &[&'static str]) -> Self {
        Self::Scalar(ScalarShape {
            kind: "string",
            choices: values.to_vec(),
        })
    }

    pub fn array(items: Self) -> Self {
        Self::Array(ArrayShape {
            kind: "array",
            items: Box::new(items),
            min_items: None,
            max_items: None,
        })
    }

    pub fn bounded_array(items: Self, min: usize, max: usize) -> Self {
        Self::Array(ArrayShape {
            kind: "array",
            items: Box::new(items),
            min_items: Some(min),
            max_items: Some(max),
        })
    }

    pub fn fixed_array(items: Self, count: usize) -> Self {
        Self::Array(ArrayShape {
            kind: "array",
            items: Box::new(items),
            min_items: Some(count),
            max_items: Some(count),
        })
    }

    pub fn object(properties: impl IntoIterator<Item = (&'static str, Self)>) -> Self {
        let properties: BTreeMap<_, _> = properties.into_iter().collect();
        let required = properties.keys().copied().collect();
        Self::Object(ObjectShape {
            kind: "object",
            additional_properties: false,
            required,
            properties,
        })
    }

    pub fn as_value(&self) -> Value {
        serde_json::to_value(self).expect("JsonShape must serialize")
    }
}

pub fn sentence_transformation() -> Value {
    JsonShape::object([
        ("original", JsonShape::string()),
        ("target_structure", JsonShape::string()),
        ("instruction", JsonShape::string()),
        ("bank", JsonShape::array(JsonShape::string())),
        (
            "accepted_orders",
            JsonShape::array(JsonShape::array(JsonShape::integer())),
        ),
        ("explanation", JsonShape::string()),
        ("incorrect_feedback", JsonShape::string()),
    ])
    .as_value()
}

pub fn sentence_pair() -> Value {
    JsonShape::object([
        ("chinese", JsonShape::string()),
        ("english", JsonShape::string()),
    ])
    .as_value()
}

pub fn translation_evaluation() -> Value {
    JsonShape::object([
        ("accurate", JsonShape::boolean()),
        ("feedback", JsonShape::string()),
        ("suggested_translation", JsonShape::string()),
    ])
    .as_value()
}

pub fn story_sentences() -> Value {
    JsonShape::object([("sentences", JsonShape::array(JsonShape::string()))]).as_value()
}

pub fn story_builder() -> Value {
    JsonShape::object([
        ("sentences", JsonShape::array(JsonShape::string())),
        ("sentence_pinyin", JsonShape::array(JsonShape::string())),
        (
            "gaps",
            JsonShape::array(JsonShape::object([
                ("id", JsonShape::integer()),
                ("sentence_index", JsonShape::integer()),
                ("answer", JsonShape::string()),
            ])),
        ),
        ("word_bank", JsonShape::array(JsonShape::string())),
    ])
    .as_value()
}

pub fn reading_draft() -> Value {
    JsonShape::object([
        ("sentences", JsonShape::array(JsonShape::string())),
        (
            "question_type",
            JsonShape::choice(&["main_idea", "character_action", "circumstances"]),
        ),
        ("question", JsonShape::string()),
        ("correct_answer", JsonShape::string()),
        (
            "distractors",
            JsonShape::fixed_array(JsonShape::string(), 2),
        ),
        ("explanation", JsonShape::string()),
    ])
    .as_value()
}

pub fn reading_comprehension() -> Value {
    JsonShape::object([
        ("sentences", JsonShape::array(JsonShape::string())),
        ("sentence_pinyin", JsonShape::array(JsonShape::string())),
        (
            "question_type",
            JsonShape::choice(&["main_idea", "character_action", "circumstances"]),
        ),
        ("question", JsonShape::string()),
        ("choices", JsonShape::array(JsonShape::string())),
        ("correct_index", JsonShape::integer()),
        ("explanation", JsonShape::string()),
    ])
    .as_value()
}

pub fn conversation_draft() -> Value {
    JsonShape::object([
        ("scenario", JsonShape::string()),
        (
            "turns",
            JsonShape::array(JsonShape::object([
                ("speaker_text", JsonShape::string()),
                ("correct_response", JsonShape::string()),
                (
                    "distractors",
                    JsonShape::fixed_array(JsonShape::string(), 2),
                ),
            ])),
        ),
    ])
    .as_value()
}

pub fn dialogue_response_draft() -> Value {
    JsonShape::object([
        ("speaker_text", JsonShape::string()),
        ("correct_response", JsonShape::string()),
        (
            "distractors",
            JsonShape::bounded_array(JsonShape::string(), 1, 2),
        ),
        ("correct_translation", JsonShape::string()),
        ("explanation", JsonShape::string()),
    ])
    .as_value()
}

pub fn conversation_practice() -> Value {
    JsonShape::object([
        ("scenario", JsonShape::string()),
        (
            "turns",
            JsonShape::array(JsonShape::object([
                ("speaker_text", JsonShape::string()),
                ("speaker_pinyin", JsonShape::string()),
                ("choices", JsonShape::array(JsonShape::string())),
                ("correct_index", JsonShape::integer()),
            ])),
        ),
    ])
    .as_value()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_distractors_are_exactly_two_in_both_contracts() {
        let reading = reading_draft();
        let conversation = conversation_draft();
        assert_eq!(reading["properties"]["distractors"]["minItems"], 2);
        assert_eq!(reading["properties"]["distractors"]["maxItems"], 2);
        assert_eq!(
            conversation["properties"]["turns"]["items"]["properties"]["distractors"]["minItems"],
            2
        );
        assert_eq!(
            conversation["properties"]["turns"]["items"]["properties"]["distractors"]["maxItems"],
            2
        );
    }

    #[test]
    fn strict_schemas_use_typed_shapes() {
        for value in [
            sentence_pair(),
            translation_evaluation(),
            story_builder(),
            story_sentences(),
            reading_draft(),
            reading_comprehension(),
            conversation_practice(),
            conversation_draft(),
            dialogue_response_draft(),
        ] {
            assert_eq!(value["type"], "object");
            assert_eq!(value["additionalProperties"], false);
            let properties = value["properties"].as_object().unwrap();
            assert_eq!(
                properties.len(),
                value["required"].as_array().unwrap().len()
            );
        }
    }
}


pub fn difficulty_metrics<'a>(ids: impl IntoIterator<Item = &'a str>) -> Value {
    let properties: Map<String, Value> = ids.into_iter().map(|id| {
        (id.to_owned(), json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["score", "rationale"],
            "properties": {
                "score": {"type": ["integer", "null"], "minimum": 1, "maximum": 10},
                "rationale": {"type": "string", "minLength": 1, "maxLength": 400}
            }
        }))
    }).collect();
    let required = properties.keys().cloned().collect::<Vec<_>>();
    json!({"type": "object", "additionalProperties": false, "required": required, "properties": properties})
}
