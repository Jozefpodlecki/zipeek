use crate::database::EntryEvidence;
use serde_json::json;
use zipeek_ai_client::ResponseFormat;

pub fn decision_format(input: &EntryEvidence) -> ResponseFormat {
    let text = json!({"type":"string","maxLength":2048});
    let nullable_text = json!({"type":["string","null"],"maxLength":2048});
    let strings = json!({"type":"array","items":{"type":"string","maxLength":512},"maxItems":32});
    let mut alternatives = vec![
        json!({"type":"object","additionalProperties":false,"required":["decision","rationale"],
            "properties":{"decision":{"type":"string","enum":["unchanged"]},"rationale":text}}),
        json!({"type":"object","additionalProperties":false,"required":["decision","reason"],
            "properties":{"decision":{"type":"string","enum":["defer"]},"reason":text}}),
    ];
    let sense_ids = input
        .senses
        .iter()
        .filter_map(|sense| sense.id)
        .collect::<Vec<_>>();
    if sense_ids.is_empty() {
        return ResponseFormat::strict_schema(
            "lexical_refinement",
            json!({"type":"object","anyOf":alternatives}),
        );
    }
    let snapshots = input
        .evidence
        .iter()
        .map(|record| record.snapshot_id)
        .collect::<Vec<_>>();
    let records = input
        .evidence
        .iter()
        .map(|record| record.record_id)
        .collect::<Vec<_>>();
    let sense = json!({"type":"object","additionalProperties":false,
    "required":["id","glosses","definition","definition_zh","usage_note","parts_of_speech","category_ids","qualifiers","regions"],
    "properties":{
        "id":{"type":"integer","enum":sense_ids}, "glosses":strings,
        "definition":nullable_text,"definition_zh":nullable_text,"usage_note":nullable_text,
        "parts_of_speech":strings,"category_ids":{"type":"array","items":{"type":"integer","minimum":1},"maxItems":32},
        "qualifiers":strings,"regions":strings
    }});
    alternatives.push(json!({"type":"object","additionalProperties":false,"required":["decision","changes"],
        "properties":{
            "decision":{"type":"string","enum":["change"]},
            "changes":{"type":"object","additionalProperties":false,
                "required":["kind","expression_subtype","senses","evidence","rationale"],
                "properties":{
                    "kind":nullable_text,"expression_subtype":nullable_text,
                    "senses":{"type":"array","items":sense,"minItems":1,"maxItems":input.senses.len()},
                    "evidence":{"type":"array","minItems":1,"maxItems":input.evidence.len(),"items":{
                        "type":"object","additionalProperties":false,"required":["snapshot_id","record_id"],
                        "properties":{"snapshot_id":{"type":"integer","enum":snapshots},"record_id":{"type":"integer","enum":records}}
                    }},"rationale":text
                }}
        }}));
    ResponseFormat::strict_schema(
        "lexical_refinement",
        json!({"type":"object","anyOf":alternatives}),
    )
}
