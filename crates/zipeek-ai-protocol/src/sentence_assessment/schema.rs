use crate::sentence_analysis::json_schema as sentence_analysis_schema;
use serde_json::{Value, json};

pub fn json_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["source", "intended_meaning", "verdict", "explanation", "suggested_revision", "pinyin", "analysis"],
        "properties": {
            "source": {"type": "string"},
            "intended_meaning": {"type": ["string", "null"]},
            "verdict": {"type": "string", "enum": ["natural", "acceptable", "needs_context", "needs_correction", "invalid"]},
            "explanation": {"type": "string"},
            "suggested_revision": {"type": ["string", "null"]},
            "pinyin": {"type": ["string", "null"]},
            "analysis": {"anyOf": [sentence_analysis_schema(), {"type": "null"}]}
        }
    })
}
