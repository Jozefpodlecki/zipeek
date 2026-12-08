use std::rc::Rc;

use serde_json::{Value, json};
use zipeek_ai_client::AiClientError;
use zipeek_ai_protocol::tool_calling::{FunctionDefinition, ToolDefinition, ToolType};
use zipeek_ai_tools::{ToolOutcome, ToolRegistry, ToolRejection, validate_value};

use super::SourceIndex;

const MAX_PAGE: usize = 10;

fn definition(
    name: &str,
    description: &str,
    properties: Value,
    required: &[&str],
) -> ToolDefinition {
    ToolDefinition {
        kind: ToolType::Function,
        function: FunctionDefinition {
            name: name.into(),
            description: description.into(),
            parameters: json!({"type":"object","properties":properties,"required":required,"additionalProperties":false}),
            strict: None,
        },
    }
}

fn text() -> Value {
    json!({"type":"string","minLength":1,"maxLength":120})
}

fn positive() -> Value {
    json!({"type":"integer","minimum":1,"maximum":4294967295u64})
}

fn page_properties(mut properties: Value) -> Value {
    properties["limit"] = json!({"type":"integer","minimum":1,"maximum":MAX_PAGE});
    properties["offset"] = json!({"type":"integer","minimum":0,"maximum":200000});
    properties
}

fn definitions() -> Vec<ToolDefinition> {
    vec![
        definition(
            "lookup_source",
            "Find exact written forms or numeric Pinyin in pinned sources. Supply a nonblank query (written Hanzi) or pinyin (numeric Pinyin); snapshot_id alone is not a search. To look up an ordinal use get_source_record instead. Snapshot IDs: 1 CEDICT, 2 proverbs, 3 idioms, 5 HSK.",
            page_properties(
                json!({"query":{"type":"string","minLength":1,"maxLength":120,"description":"Exact simplified or traditional written form. Required if pinyin is absent."},"pinyin":{"type":"string","minLength":1,"maxLength":120,"description":"Exact numeric Pinyin, such as mian3. Required if query is absent."},"snapshot_id":{"type":"integer","minimum":1,"maximum":5,"description":"Optional source filter, not a record ordinal."}}),
            ),
            &[],
        ),
        definition(
            "get_source_record",
            "Retrieve one original source record by snapshot and one-based ordinal.",
            json!({"snapshot_id":{"type":"integer","minimum":1,"maximum":5},"record_id":positive()}),
            &["snapshot_id", "record_id"],
        ),
        definition(
            "lookup_curated_entry",
            "Find existing canonical entries by exact main or alternative written form.",
            page_properties(json!({"query":text()})),
            &["query"],
        ),
        definition(
            "query_categories",
            "Search active category labels, slugs and definitions. Returns actual taxonomy identities.",
            page_properties(json!({"query":text()})),
            &["query"],
        ),
        definition(
            "query_grammar_patterns",
            "Search grammar catalogue by text or numeric ID.",
            page_properties(json!({"query":text()})),
            &["query"],
        ),
        definition(
            "get_difficulty_framework",
            "Retrieve the versioned difficulty framework and overall scale.",
            json!({}),
            &[],
        ),
        definition(
            "get_difficulty_rubric",
            "Retrieve one metric and its ten scoring anchors.",
            json!({"entity":{"type":"string","enum":["hanzi","vocabulary","grammar"]},"metric":text()}),
            &["entity", "metric"],
        ),
        definition(
            "query_difficulty_examples",
            "Retrieve illustrative calibration profiles, not accepted assessments.",
            json!({}),
            &[],
        ),
    ]
}

fn page<T: serde::Serialize>(rows: Vec<T>, args: &Value) -> Value {
    let offset = args["offset"].as_u64().unwrap_or(0) as usize;
    let limit = args["limit"].as_u64().unwrap_or(5) as usize;
    let total = rows.len();
    json!({"total":total,"offset":offset,"next_offset":(offset.saturating_add(limit)<total).then_some(offset.saturating_add(limit)),"items":rows.into_iter().skip(offset).take(limit).collect::<Vec<_>>()})
}

/// Domain constraints that the supported JSON Schema subset cannot express.
fn validate_lookup_arguments(name: &str, args: &Value) -> Result<(), ToolRejection> {
    for key in ["snapshot_id", "record_id", "limit", "offset"] {
        if args.get(key).is_some_and(|value| value.as_u64().is_none()) {
            return Err(ToolRejection::InvalidArguments(format!(
                "{key} must be an unsigned integer."
            )));
        }
    }
    if name == "lookup_source" {
        let written = args["query"].as_str();
        let reading = args["pinyin"].as_str();
        if written.is_none_or(|value| value.trim().is_empty())
            && reading.is_none_or(|value| value.trim().is_empty())
        {
            return Err(ToolRejection::InvalidArguments(
                "Supply query (exact written Hanzi) or pinyin (numeric Pinyin); use get_source_record for a record ordinal.".into(),
            ));
        }
        if written.is_some_and(|value| value.trim().is_empty())
            || reading.is_some_and(|value| value.trim().is_empty())
        {
            return Err(ToolRejection::InvalidArguments(
                "Omit unused search terms instead of supplying whitespace.".into(),
            ));
        }
    } else if args["query"]
        .as_str()
        .is_some_and(|value| value.trim().is_empty())
    {
        return Err(ToolRejection::InvalidArguments(
            "Supply a nonblank query.".into(),
        ));
    }
    Ok(())
}

pub fn invoke(index: &SourceIndex, name: &str, args: Value) -> Result<Value, AiClientError> {
    let definition = definitions()
        .into_iter()
        .find(|item| item.function.name == name)
        .ok_or_else(|| AiClientError::Message("Unknown compiler lookup tool".into()))?;
    validate_value(&definition.function.parameters, &args).map_err(AiClientError::Contract)?;
    match invoke_validated(index, name, args)? {
        ToolOutcome::Success(value) => Ok(value),
        ToolOutcome::Rejected(error) => Err(AiClientError::Message(error.message())),
    }
}

// The registry validates the wire schema before invoking this handler; the CLI
// does the same above. Both paths share the domain constraints and lookup logic.
pub(super) fn invoke_validated(
    index: &SourceIndex,
    name: &str,
    args: Value,
) -> Result<ToolOutcome, AiClientError> {
    tracing::debug!(tool = name, query_present = args["query"].is_string(),
        pinyin_present = args["pinyin"].is_string(),
        snapshot_id = ?args["snapshot_id"].as_u64(), record_id = ?args["record_id"].as_u64(),
        "Validating compiler lookup selectors");
    if let Err(rejection) = validate_lookup_arguments(name, &args) {
        return Ok(ToolOutcome::Rejected(rejection));
    }
    let query = args["query"].as_str().unwrap_or_default();
    let lower = query.to_lowercase();
    let result = match name {
        "lookup_source" => page(
            index.find(
                args["query"].as_str(),
                args["pinyin"].as_str(),
                args["snapshot_id"].as_u64().map(|id| id as u32),
            ),
            &args,
        ),
        "get_source_record" => {
            json!({"record":index.record(args["snapshot_id"].as_u64().unwrap_or(0) as u32,args["record_id"].as_u64().unwrap_or(0) as u32)})
        }
        "lookup_curated_entry" => page(index.curated(query), &args),
        "query_categories" => page(
            index
                .dictionary
                .categories
                .iter()
                .filter(|category| {
                    !category.retired
                        && (query.parse::<u32>().map_or_else(
                            |_| {
                                [&category.label, &category.slug, &category.description]
                                    .iter()
                                    .any(|field| field.to_lowercase().contains(&lower))
                            },
                            |id| category.id.get() == id,
                        ))
                })
                .collect(),
            &args,
        ),
        "query_grammar_patterns" => page(
            index
                .grammar
                .iter()
                .filter(|row| {
                    query.parse::<u32>().map_or_else(
                        |_| {
                            row.as_object().is_some_and(|fields| {
                                fields.values().any(|value| {
                                    value
                                        .as_str()
                                        .is_some_and(|field| field.to_lowercase().contains(&lower))
                                })
                            })
                        },
                        |id| {
                            row["id"]
                                .as_str()
                                .and_then(|value| value.parse::<u32>().ok())
                                == Some(id)
                        },
                    )
                })
                .collect(),
            &args,
        ),
        "get_difficulty_framework" => {
            json!({"framework":index.methodology.get("framework"),"scale":index.methodology.get("scale")})
        }
        "get_difficulty_rubric" => {
            let metric = index
                .methodology
                .get(args["entity"].as_str().unwrap_or_default())
                .and_then(|value| value["metrics"].as_array())
                .and_then(|items| items.iter().find(|item| item["id"] == args["metric"]));
            json!({"metric":metric})
        }
        "query_difficulty_examples" => json!({"calibration":index.methodology.get("calibration")}),
        _ => {
            return Err(AiClientError::Message(
                "Unknown compiler lookup tool".into(),
            ));
        }
    };
    tracing::debug!(tool = name, query_chars = query.chars().count(),
        snapshot_id = ?args["snapshot_id"].as_u64(), record_id = ?args["record_id"].as_u64(),
        total = ?result["total"].as_u64(), returned_items = ?result["items"].as_array().map(Vec::len),
        "Compiler lookup completed");
    let size = result.to_string().len();
    if size > 32 * 1024 {
        return Ok(ToolOutcome::Rejected(ToolRejection::ResultTooLarge {
            actual: size,
            limit: 32 * 1024,
        }));
    }
    Ok(ToolOutcome::Success(result))
}

pub fn registry(index: Rc<SourceIndex>) -> Result<ToolRegistry, AiClientError> {
    register_selected(index, |_| true)
}

pub fn editorial_registry(index: Rc<SourceIndex>) -> Result<ToolRegistry, AiClientError> {
    register_selected(index, |name| {
        matches!(
            name,
            "lookup_source"
                | "get_source_record"
                | "lookup_curated_entry"
                | "query_categories"
                | "query_grammar_patterns"
        )
    })
}

fn register_selected(
    index: Rc<SourceIndex>,
    include: impl Fn(&str) -> bool,
) -> Result<ToolRegistry, AiClientError> {
    let mut registry = ToolRegistry::default();
    for definition in definitions()
        .into_iter()
        .filter(|definition| include(&definition.function.name))
    {
        let name = definition.function.name.clone();
        let index = Rc::clone(&index);
        registry.register_with_rejections(definition, move |args| {
            let index = Rc::clone(&index);
            let name = name.clone();
            async move { invoke_validated(&index, &name, args) }
        })?;
    }
    Ok(registry)
}
