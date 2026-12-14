use serde_json::json;
use zipeek_ai_protocol::json_schema::{validate_schema, validate_value};

#[test]
fn alternatives_enforce_discriminators_required_fields_and_unknown_fields() {
    let schema = json!({"type":"object","anyOf":[
        {"type":"object","additionalProperties":false,"required":["decision","rationale"],"properties":{
            "decision":{"type":"string","enum":["unchanged"]},"rationale":{"type":"string","minLength":1}}},
        {"type":"object","additionalProperties":false,"required":["decision","changes"],"properties":{
            "decision":{"type":"string","enum":["change"]},"changes":{"type":"array","minItems":1,"items":{"type":"integer","enum":[7]}}}}
    ]});
    validate_schema(&schema).unwrap();
    assert!(validate_value(&schema, &json!({"decision":"unchanged","rationale":"supported"})).is_ok());
    assert!(validate_value(&schema, &json!({"decision":"change","changes":[7]})).is_ok());
    for invalid in [
        json!({"decision":"change","rationale":"missing changes"}),
        json!({"decision":"change","changes":[8]}),
        json!({"decision":"unchanged","rationale":"supported","changes":[7]}),
    ] {
        assert!(validate_value(&schema, &invalid).is_err());
    }
}

#[test]
fn alternatives_are_bounded_and_validate_every_branch() {
    for schema in [
        json!({"type":"object","anyOf":[]}),
        json!({"type":"object","anyOf":vec![json!({"type":"object"});9]}),
        json!({"type":"object","anyOf":[{"type":"object","$ref":"untrusted"}]}),
    ] {
        assert!(validate_schema(&schema).is_err());
    }
}
