use serde_json::Value;
use zipeek_ai_core::{GenerationError, GenerationFormat};

use crate::contract_schema::{matches_schema, schema_for};

pub(super) struct StructuredOutput {
    text: String,
    schema: Option<Value>,
    generic: bool,
}

impl StructuredOutput {
    pub(super) fn new(format: GenerationFormat) -> Self {
        Self {
            text: String::new(),
            schema: schema_for(&format),
            generic: matches!(format, GenerationFormat::JsonSchema { .. }),
        }
    }

    pub(super) fn append(&mut self, chunk: &str) {
        if self.schema.is_some() {
            self.text.push_str(chunk);
        }
    }

    pub(super) fn validate(&self) -> Result<(), GenerationError> {
        let Some(schema) = &self.schema else {
            return if self.generic {
                Err(GenerationError::InvalidRequest(
                    "invalid custom JSON schema",
                ))
            } else {
                Ok(())
            };
        };
        if serde_json::from_str::<Value>(&self.text).is_ok_and(|value| {
            if self.generic {
                zipeek_ai_protocol::json_schema::validate_value(schema, &value).is_ok()
            } else {
                matches_schema(&value, schema)
            }
        }) {
            Ok(())
        } else {
            Err(GenerationError::Backend(
                "Model response does not match the required JSON schema".into(),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_schema_validates_nullable_numeric_bounds() {
        let schema_json = serde_json::json!({"type":"object","properties":{
            "score":{"type":["integer","null"],"minimum":1,"maximum":10}
        },"required":["score"],"additionalProperties":false})
        .to_string();
        let format = GenerationFormat::JsonSchema {
            name: "test_score".into(),
            schema_json,
        };
        for (text, valid) in [
            (r#"{"score":null}"#, true),
            (r#"{"score":10}"#, true),
            (r#"{"score":11}"#, false),
            (r#"{"score":2,"invented":true}"#, false),
        ] {
            let mut output = StructuredOutput::new(format.clone());
            output.append(text);
            assert_eq!(output.validate().is_ok(), valid);
        }
    }

    #[test]
    fn validates_complete_json_across_streamed_chunks() {
        let mut output = StructuredOutput::new(GenerationFormat::Matching);
        output.append(r#"{"words":[{"hanzi":"猫","meaning":"#);
        assert!(output.validate().is_err());
        output.append(r#""cat"}]}"#);
        assert!(output.validate().is_ok());
    }

    #[test]
    fn rejects_wrong_types_trailing_output_and_missing_fields() {
        for text in [
            r#"{"words":[{"hanzi":"猫","pinyin":2,"meaning":"cat"}]}"#,
            r#"{}"#,
            r#"{"words":[{"hanzi":"猫","pinyin":"māo","meaning":"cat"}]} trailing"#,
        ] {
            let mut output = StructuredOutput::new(GenerationFormat::Matching);
            output.append(text);
            assert!(output.validate().is_err());
        }
        let mut output = StructuredOutput::new(GenerationFormat::Text);
        output.append("Plain text");
        assert!(output.validate().is_ok());
    }
}
