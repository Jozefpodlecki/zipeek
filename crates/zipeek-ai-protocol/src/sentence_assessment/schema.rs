use serde_json::{Value, json};

pub fn json_schema() -> Value {
    let form = json!({"type":"object","additionalProperties":false,"required":["language_code","orthography_code","text"],"properties":{"language_code":{"type":"string"},"orthography_code":{"type":"string"},"text":{"type":"string"}}});
    let draft = json!({"type":"object","additionalProperties":false,"required":["forms","intended_meaning"],"properties":{"forms":{"type":"array","items":form},"intended_meaning":{"type":["string","null"]}}});
    json!({"type":"object","additionalProperties":false,"required":["forms","intended_meaning","verdict","explanation","suggested_revision","analysis"],"properties":{
        "forms":{"type":"array","items":form},"intended_meaning":{"type":["string","null"]},
        "verdict":{"type":"string","enum":["natural","acceptable","needs_context","needs_correction","invalid"]},
        "explanation":{"type":"object","additionalProperties":false,"required":["language_code","text"],"properties":{"language_code":{"type":"string"},"text":{"type":"string"}}},
        "suggested_revision":{"anyOf":[draft,{"type":"null"}]},
        "analysis":{"anyOf":[crate::sentence_analysis::json_schema(),{"type":"null"}]}
    }})
}
