use serde_json::{Value, json};

fn object(properties: Value) -> Value {
    let required = properties.as_object().map(|fields| fields.keys().cloned().collect::<Vec<_>>()).unwrap_or_default();
    json!({"type":"object", "additionalProperties":false, "required":required, "properties":properties})
}
fn string() -> Value { json!({"type":"string"}) }
fn array(items: Value) -> Value { json!({"type":"array", "items":items}) }
fn nullable(value: Value) -> Value { json!({"anyOf":[value,{"type":"null"}]}) }
fn language_text() -> Value { object(json!({"language_code":string(),"text":string()})) }
fn transcription() -> Value { object(json!({"notation_code":string(),"variety_code":{"type":["string","null"]},"text":string()})) }
fn span() -> Value { object(json!({"start":{"type":"integer","minimum":0},"end":{"type":"integer","minimum":1}})) }

pub fn json_schema() -> Value {
    object(json!({
        "pronunciations":array(object(json!({"form_position":{"type":"integer","minimum":0},"transcription":transcription()}))),
        "translations":array(object(json!({"language_code":string(),"kind":{"type":"string","enum":["natural","literal","intended"]},"text":string()}))),
        "proficiency":array(object(json!({"framework_code":string(),"level_code":string()}))),
        "alternatives":array(string()),"features":array(string()),"nuance":array(string()),"rationale":string(),
        "vocabulary":array(object(json!({"form_position":{"type":"integer","minimum":0},"surface_text":string(),"span":span(),"meaning":nullable(language_text()),"pronunciation":nullable(transcription()),"lexical_reference":{"type":"null"}}))),
        "grammar":array(object(json!({"form_position":{"type":"integer","minimum":0},"pattern":string(),"explanation":language_text(),"example_fragment":string(),"span":span()}))),
        "notes":array(string())
    }))
}
