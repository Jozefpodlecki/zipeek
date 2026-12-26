use super::{NativeRefinement, state::now_ms};
use crate::database::ResearchQuery;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use tracing::warn;
use zipeek_ai_client::*;
use zipeek_ai_tools::ToolRegistry;
use zipeek_db::refinement::Claim;

const MAX_CATEGORY_QUERIES: usize = 4;
const MAX_CATEGORY_CANDIDATES: usize = 12;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query {
    query: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CategoryQueries {
    queries: Vec<String>,
}

#[derive(Default, Serialize)]
pub(super) struct CategoryCandidates {
    pub queries: Vec<String>,
    pub ignored_pos_terms: Vec<String>,
    pub candidates: Vec<Value>,
}

fn is_pos(query: &str) -> bool {
    matches!(
        query.replace([' ', '-'], "_").as_str(),
        "noun"
            | "proper_noun"
            | "verb"
            | "adjective"
            | "adverb"
            | "pronoun"
            | "numeral"
            | "classifier"
            | "preposition"
            | "conjunction"
            | "particle"
            | "auxiliary"
            | "interjection"
            | "onomatopoeia"
            | "localizer"
            | "time_word"
            | "part_of_speech"
            | "pos"
    )
}

pub(super) fn gloss_queries<'a>(glosses: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    glosses
        .into_iter()
        .flat_map(|gloss| gloss.split(';'))
        .map(|gloss| gloss.trim().to_lowercase())
        .map(|query| query.strip_prefix("to ").unwrap_or(&query).to_owned())
        .filter(|query| {
            !query.is_empty()
                && query.chars().count() <= 128
                && !query.chars().any(char::is_control)
                && !is_pos(query)
        })
        .filter(|query| seen.insert(query.clone()))
        .take(MAX_CATEGORY_QUERIES)
        .collect()
}

pub(super) async fn category_candidates(
    worker: &NativeRefinement,
    queries: impl IntoIterator<Item = String>,
) -> Result<CategoryCandidates, AiClientError> {
    let mut result = CategoryCandidates::default();
    let mut seen_queries = BTreeSet::new();
    let mut batches = Vec::new();
    for query in queries.into_iter().take(MAX_CATEGORY_QUERIES) {
        let query = query.trim().to_lowercase();
        if query.is_empty() || query.chars().count() > 128 || query.chars().any(char::is_control) {
            return Err(AiClientError::Message(
                "Category queries must contain 1–128 characters without control characters".into(),
            ));
        }
        if !seen_queries.insert(query.clone()) {
            continue;
        }
        if is_pos(&query) {
            result.ignored_pos_terms.push(query);
            continue;
        }
        let rows = worker
            .0
            .database
            .research_dictionary(ResearchQuery::Categories, query.clone())
            .await
            .map_err(|error| AiClientError::Message(error.to_string()))?;
        let Value::Array(rows) = rows else {
            return Err(AiClientError::Message(
                "Unexpected category search response".into(),
            ));
        };
        result.queries.push(query.clone());
        batches.push((query, rows));
    }
    result.candidates = merge_categories(&batches);
    Ok(result)
}

fn merge_categories(batches: &[(String, Vec<Value>)]) -> Vec<Value> {
    let mut candidates = Vec::new();
    let mut positions = BTreeMap::<u64, usize>::new();
    for rank in 0..MAX_CATEGORY_CANDIDATES {
        for (query, rows) in batches {
            let Some(row) = rows.get(rank) else {
                continue;
            };
            let Some(id) = row.get("id").and_then(Value::as_u64) else {
                continue;
            };
            if let Some(position) = positions.get(&id) {
                let matched = candidates
                    .get_mut(*position)
                    .and_then(|value: &mut Value| value.get_mut("matched_queries"))
                    .and_then(Value::as_array_mut);
                if let Some(matched) = matched {
                    if !matched
                        .iter()
                        .any(|term| term.as_str() == Some(query.as_str()))
                    {
                        matched.push(Value::String(query.clone()));
                    }
                }
            } else if candidates.len() < MAX_CATEGORY_CANDIDATES {
                let mut row = row.clone();
                row["matched_queries"] = json!([query]);
                positions.insert(id, candidates.len());
                candidates.push(row);
            }
        }
    }
    candidates
}

pub(super) async fn record_diagnostic_event(
    worker: &NativeRefinement,
    claim: &Claim,
    stage: &str,
    payload: Value,
) {
    let encoded = payload.to_string();
    let encoded = if encoded.chars().count() <= 8192 {
        encoded
    } else {
        let mut summary = payload;
        if let Some(object) = summary.as_object_mut() {
            object.remove("result");
            object.insert("result_omitted".into(), Value::Bool(true));
        }
        summary.to_string()
    };
    if let Err(error) = worker
        .0
        .database
        .record_refinement_event(claim, stage, encoded)
        .await
    {
        warn!(target_id = %claim.target, attempt = claim.attempt, %error, stage, "Refinement diagnostics could not be recorded");
    }
}

pub fn register_dictionary_tools(
    registry: &mut ToolRegistry,
    worker: &NativeRefinement,
    claim: &Claim,
) -> Result<(), AiClientError> {
    let definitions: [(&str, &str, ResearchQuery); 3] = [
        (
            "search_lexical_entries",
            "Find exact written dictionary entries; returns IDs and readings.",
            ResearchQuery::Entries,
        ),
        (
            "search_lexical_categories",
            "Batch search active semantic-domain category IDs by English terms only if attached candidates are insufficient. Submit up to four distinct semantic terms together. POS labels are ignored. Categories are optional; finish without new categories if no domain is supported. Never invent IDs.",
            ResearchQuery::Categories,
        ),
        (
            "search_grammar_patterns",
            "Find registered grammar patterns for linguistic context.",
            ResearchQuery::Grammar,
        ),
    ];
    for (name, description, kind) in definitions {
        let text_schema = json!({"type":"string","minLength":1,"maxLength":128});
        let parameters = if matches!(kind, ResearchQuery::Categories) {
            json!({"type":"object","properties":{"queries":{"type":"array","minItems":1,"maxItems":MAX_CATEGORY_QUERIES,"items":text_schema}},"required":["queries"],"additionalProperties":false})
        } else {
            json!({"type":"object","properties":{"query":text_schema},"required":["query"],"additionalProperties":false})
        };
        let definition = ToolDefinition {
            kind: ToolType::Function,
            function: FunctionDefinition {
                name: name.into(),
                description: description.into(),
                parameters,
                strict: Some(true),
            },
        };
        let worker = worker.clone();
        let claim = claim.clone();
        registry.register(definition, move |value| {
            let worker = worker.clone();
            let claim = claim.clone();
            async move {
                let started = now_ms();
                worker.event(name, value.to_string());
                worker.control().tool_called();
                let arguments = value.clone();
                let result = match kind {
                    ResearchQuery::Categories => {
                        let CategoryQueries { queries } = serde_json::from_value(value).map_err(AiClientError::Json)?;
                        category_candidates(&worker, queries).await.and_then(|result| serde_json::to_value(result).map_err(AiClientError::Json))
                    }
                    _ => {
                        let Query { query } = serde_json::from_value(value).map_err(AiClientError::Json)?;
                        worker.0.database.research_dictionary(kind, query).await
                            .map_err(|error| AiClientError::Message(error.to_string()))
                    }
                };
                let elapsed_ms = now_ms().saturating_sub(started);
                let payload = match &result {
                    Ok(value) => json!({"arguments":arguments,"elapsed_ms":elapsed_ms,"result_count":value.as_array().or_else(|| value.get("candidates").and_then(Value::as_array)).map_or(0, Vec::len),"result":value}),
                    Err(error) => json!({"arguments":arguments,"elapsed_ms":elapsed_ms,"error":error.to_string()}),
                };
                record_diagnostic_event(&worker, &claim, name, payload).await;
                worker.control().set_execution_phase("reasoning");
                result
            }
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn gloss_queries_normalize_and_deduplicate() {
        assert_eq!(
            gloss_queries(["to bear; to shoulder", "noun", "BEAR", "burden"]),
            ["bear", "shoulder", "burden"]
        );
    }

    #[test]
    fn candidate_merge_interleaves_glosses_and_retains_matches() {
        let first = (1..=12).map(|id| json!({"id":id})).collect();
        let second = vec![json!({"id":13}), json!({"id":1})];
        let candidates =
            merge_categories(&[("burden".into(), first), ("responsibility".into(), second)]);
        assert_eq!(candidates.len(), 12);
        assert_eq!(candidates[0]["id"], 1);
        assert_eq!(candidates[1]["id"], 13);
        assert_eq!(
            candidates[0]["matched_queries"],
            json!(["burden", "responsibility"])
        );
    }

    #[test]
    fn grammatical_labels_are_not_semantic_queries() {
        for value in ["noun", "verb", "proper noun", "time-word", "pos"] {
            assert!(is_pos(value));
        }
        for value in ["burden", "financial obligation", "responsibility"] {
            assert!(!is_pos(value));
        }
    }
}
