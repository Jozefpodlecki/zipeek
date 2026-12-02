use serde_json::Value;
use zipeek_ai_core::{GenerationError, GenerationFormat};

use crate::contract_schema::{matches_schema, schema_for};

pub(super) struct StructuredOutput {
    text: String,
    schema: Option<Value>,
}

impl StructuredOutput {
    pub(super) fn new(format: GenerationFormat) -> Self {
        Self {
            text: String::new(),
            schema: schema_for(&format),
        }
    }

    pub(super) fn append(&mut self, chunk: &str) {
        if self.schema.is_some() {
            self.text.push_str(chunk);
        }
    }

    pub(super) fn validate(&self) -> Result<(), GenerationError> {
        let Some(schema) = &self.schema else {
            return Ok(());
        };
        if serde_json::from_str::<Value>(&self.text)
            .is_ok_and(|value| matches_schema(&value, schema))
        {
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
    fn validates_complete_json_across_streamed_chunks() {
        let mut output = StructuredOutput::new(GenerationFormat::Matching);
        output.append(r#"{"words":[{"hanzi":"猫","pinyin":"māo","meaning":"#);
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
