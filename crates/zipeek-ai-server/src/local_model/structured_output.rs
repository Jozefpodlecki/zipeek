use serde_json::Value;
use zipeek_ai_core::{GenerationError, GenerationFormat};

use zipeek_ai_protocol::json_schema::validate_value;

use crate::contract_schema::{schema_for, schema_name, schema_violation};

pub(super) struct StructuredOutput {
    text: String,
    schema: Option<Value>,
    generic: bool,
    name: String,
}

impl StructuredOutput {
    pub(super) fn new(format: GenerationFormat) -> Self {
        Self {
            text: String::new(),
            schema: schema_for(&format),
            name: schema_name(&format).to_owned(),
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
        let invalid = |reason: String| {
            tracing::warn!(schema = %self.name, content_bytes = self.text.len(), reason = %reason, "Structured output rejected");
            GenerationError::InvalidResponse(format!(
                "schema {} ({} content bytes): {reason}",
                self.name,
                self.text.len(),
            ))
        };
        let value = serde_json::from_str::<Value>(&self.text).map_err(|error| {
            invalid(format!(
                "invalid JSON at line {}, column {} ({:?})",
                error.line(),
                error.column(),
                error.classify(),
            ))
        })?;
        if self.generic {
            validate_value(schema, &value).map_err(|error| invalid(error.to_string()))?;
        } else if let Some(reason) = schema_violation(&value, schema, "$") {
            return Err(invalid(reason));
        }
        Ok(())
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
    fn invalid_response_reports_schema_and_path_without_content() {
        let mut output = StructuredOutput::new(GenerationFormat::StorySentences);
        output.append(r#"{"sentences":["private",2]}"#);
        let Err(GenerationError::InvalidResponse(detail)) = output.validate() else {
            panic!("expected typed response failure");
        };
        assert!(detail.contains("story_sentences"));
        assert!(detail.contains("$.sentences[1]"));
        assert!(!detail.contains("private"));
    }

    #[test]
    fn validates_complete_json_across_streamed_chunks() {
        let mut output = StructuredOutput::new(GenerationFormat::StorySentences);
        output.append(r#"{"sentences":["猫"#);
        assert!(output.validate().is_err());
        output.append(r#"猫"]}"#);
        assert!(output.validate().is_ok());
    }

    #[test]
    fn rejects_wrong_types_trailing_output_and_missing_fields() {
        for text in [
            r#"{"sentences":[2]}"#,
            r#"{}"#,
            r#"{"sentences":["猫"]} trailing"#,
        ] {
            let mut output = StructuredOutput::new(GenerationFormat::StorySentences);
            output.append(text);
            assert!(output.validate().is_err());
        }
        let mut output = StructuredOutput::new(GenerationFormat::Text);
        output.append("Plain text");
        assert!(output.validate().is_ok());
    }
}
