use serde::{Deserialize, Serialize};
use zipeek_ai_client::{AiClientError, FunctionDefinition, ToolDefinition, ToolType};
use zipeek_ai_tools::ToolRegistry;
use zipeek_db::refinement::{Claim, RefinementRequest};
use super::NativeRefinement;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query { query: String }

#[derive(Serialize)]
struct QuerySchema {
    #[serde(rename = "type")]
    kind: &'static str,
    properties: QueryProperties,
    required: [&'static str; 1],
    #[serde(rename = "additionalProperties")]
    additional_properties: bool,
}

#[derive(Serialize)]
struct QueryProperties { query: TextSchema }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TextSchema {
    #[serde(rename = "type")]
    kind: &'static str,
    min_length: usize,
    max_length: usize,
}

pub fn register_dictionary_tools(registry: &mut ToolRegistry, worker: &NativeRefinement, claim: &Claim) -> Result<(), AiClientError> {
    type RequestFactory = fn(String) -> RefinementRequest;
    let definitions: [(&str, &str, RequestFactory); 3] = [
        ("search_lexical_entries", "Find exact written dictionary entries; returns IDs and readings.", |query| RefinementRequest::Search { query }),
        ("search_lexical_categories", "Find active registered category IDs by English label or description. Never invent IDs.", |query| RefinementRequest::Categories { query }),
        ("search_grammar_patterns", "Find registered grammar patterns for linguistic context.", |query| RefinementRequest::Grammar { query }),
    ];
    for (name, description, make_request) in definitions {
        let schema = QuerySchema { kind: "object", properties: QueryProperties { query: TextSchema { kind: "string", min_length: 1, max_length: 128 } }, required: ["query"], additional_properties: false };
        let definition = ToolDefinition { kind: ToolType::Function, function: FunctionDefinition { name: name.into(), description: description.into(), parameters: serde_json::to_value(schema).map_err(AiClientError::Json)?, strict: Some(true) } };
        let worker = worker.clone();
        let claim = claim.clone();
        registry.register(definition, move |value| {
            let worker = worker.clone();
            let claim = claim.clone();
            async move {
                let Query { query } = serde_json::from_value(value).map_err(AiClientError::Json)?;
                worker.event(name, query.clone());
                worker.control().status.tool_calls += 1;
                worker.0.database.refinement(RefinementRequest::Event { claim, stage: name.into(), payload: query.clone() }).await.map_err(|error| AiClientError::Message(error.to_string()))?;
                worker.0.database.refinement(make_request(query)).await.map_err(|error| AiClientError::Message(error.to_string()))
            }
        })?;
    }
    Ok(())
}
