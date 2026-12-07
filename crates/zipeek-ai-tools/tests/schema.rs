use serde_json::json;
use zipeek_ai_protocol::tool_calling::{
    FunctionDefinition, ToolChoice, ToolDefinition, ToolType, validate_tools,
};
use zipeek_ai_tools::{validate_schema, validate_value};

fn tool() -> ToolDefinition {
    ToolDefinition {
        kind: ToolType::Function,
        function: FunctionDefinition {
            name: "lookup".into(),
            description: "Read-only test lookup".into(),
            parameters: json!({"type":"object","properties":{"id":{"type":"integer","minimum":1,"maximum":20}},"required":["id"],"additionalProperties":false}),
            strict: Some(true),
        },
    }
}

#[test]
fn schemas_reject_unknown_fields_out_of_range_and_unsupported_keywords() {
    let parameters = tool().function.parameters;
    assert!(validate_value(&parameters, &json!({"id":2})).is_ok());
    for invalid in [
        json!({}),
        json!({"id":0}),
        json!({"id":21}),
        json!({"id":"2"}),
        json!({"id":2,"sql":"DROP TABLE example"}),
    ] {
        assert!(validate_value(&parameters, &invalid).is_err());
    }
    assert!(validate_schema(&json!({"type":"string","pattern":".*"})).is_err());
    assert!(validate_schema(&json!({"type":"string","minimum":0})).is_err());
    assert!(validate_schema(&json!({"type":"array"})).is_err());
    assert!(validate_tools(&[tool(), tool()], &ToolChoice::default()).is_err());
}

#[test]
fn nested_arrays_nullable_fields_and_bounds_are_validated() {
    let schema = json!({"type":"object","properties":{"names":{"type":"array","minItems":1,"maxItems":2,"items":{"type":["string","null"],"maxLength":3}}},"required":["names"],"additionalProperties":false});
    assert!(validate_value(&schema, &json!({"names":["中文",null]})).is_ok());
    assert!(validate_value(&schema, &json!({"names":[]})).is_err());
    assert!(validate_value(&schema, &json!({"names":["long"]})).is_err());
}
