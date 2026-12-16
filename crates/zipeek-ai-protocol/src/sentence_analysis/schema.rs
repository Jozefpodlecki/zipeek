use serde_json::{Value, json};

fn span_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["start", "end"],
        "properties": {
            "start": {"type": "integer", "minimum": 0},
            "end": {"type": "integer", "minimum": 1}
        }
    })
}

pub fn json_schema() -> Value {
    let string = || json!({"type": "string"});
    let string_array = || json!({"type":"array", "items":{"type":"string"}});
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["translation", "alternatives", "features", "nuance", "estimated_hsk", "rationale", "vocabulary", "grammar", "notes"],
        "properties": {
            "translation": string(),
            "alternatives": string_array(),
            "features": string_array(),
            "nuance": string_array(),
            "estimated_hsk": {"type": ["integer", "null"]},
            "rationale": string(),
            "vocabulary": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["hanzi", "meaning", "pinyin", "span"],
                    "properties": {
                        "hanzi": string(),
                        "meaning": string(),
                        "pinyin": string(),
                        "span": span_schema()
                    }
                }
            },
            "grammar": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["pattern", "explanation", "example_fragment", "span"],
                    "properties": {
                        "pattern": string(),
                        "explanation": string(),
                        "example_fragment": string(),
                        "span": span_schema()
                    }
                }
            },
            "notes": string_array()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_requires_all_nine_properties_and_disallows_extras() {
        let schema = json_schema();
        let properties = schema["properties"].as_object().unwrap();
        let required = schema["required"].as_array().unwrap();
        assert_eq!(required.len(), 9);
        assert_eq!(properties.len(), required.len());
        assert_eq!(schema["additionalProperties"], false);
        assert_eq!(
            schema["properties"]["vocabulary"]["items"]["additionalProperties"],
            false
        );
        assert_eq!(
            schema["properties"]["grammar"]["items"]["additionalProperties"],
            false
        );
        assert_eq!(
            schema["properties"]["estimated_hsk"]["type"],
            json!(["integer", "null"])
        );
    }
}
