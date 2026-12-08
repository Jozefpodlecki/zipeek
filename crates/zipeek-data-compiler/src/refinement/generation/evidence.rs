use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use zipeek_ai_client::{CalledFunction, ToolCall, ToolMessage, ToolRole, ToolType};
use zipeek_ai_tools::ToolRejection;

use super::super::proposal::invalid;
use super::plan::Seed;
use crate::{error::Result, lookup::SourceIndex};

#[derive(serde::Serialize)]
pub struct RetrievedEvidence {
    tool: String,
    result: Value,
}

#[derive(Default)]
pub struct Evidence {
    pub results: Vec<RetrievedEvidence>,
    pub rejected_calls: usize,
    sources: BTreeSet<(u32, u32)>,
    categories: BTreeSet<u32>,
    grammar: BTreeSet<u32>,
    pub tools: BTreeSet<String>,
}

fn id(value: &Value) -> Option<u32> {
    value
        .as_u64()
        .and_then(|id| u32::try_from(id).ok())
        .or_else(|| value.as_str().and_then(|id| id.parse().ok()))
}

impl Evidence {
    pub fn local_history(
        index: &SourceIndex,
        seed: &Seed,
        max_result_bytes: usize,
    ) -> Result<Vec<ToolMessage>> {
        let mut history = Vec::new();
        let mut bytes = 0usize;
        let mut retain = |tool: &str, args: Value, result: Value| {
            let content = result.to_string();
            if history.len() / 2 >= 8
                || content.len() > max_result_bytes
                || bytes + content.len() > 4096
            {
                tracing::debug!(tool, "Omitting oversized optional local evidence");
                return;
            }
            bytes += content.len();
            let id = format!("compiler-{}", history.len() / 2 + 1);
            let mut call = ToolMessage::text(ToolRole::Assistant, "");
            call.content = None;
            call.tool_calls.push(ToolCall {
                id: id.clone(),
                kind: ToolType::Function,
                function: CalledFunction {
                    name: tool.into(),
                    arguments: args.to_string(),
                },
            });
            history.push(call);
            history.push(ToolMessage::result(id, content));
        };
        for snapshot in 2..=4 {
            if let Some(matches) = seed.matches.get(&snapshot) {
                for &ordinal in matches.first_record_ids.iter().take(2) {
                    let record = index
                        .record(snapshot, ordinal)
                        .ok_or_else(|| invalid("planned supplementary source record is missing"))?;
                    retain(
                        "get_source_record",
                        json!({"snapshot_id":snapshot,"record_id":ordinal}),
                        json!({"record":record}),
                    );
                }
            }
        }
        let forms: BTreeSet<_> = [seed.simplified.as_str(), seed.traditional.as_str()]
            .into_iter()
            .chain(
                seed.forms
                    .iter()
                    .flat_map(|form| [form.simplified.as_str(), form.traditional.as_str()]),
            )
            .collect();
        for form in forms {
            let curated = index.curated(form);
            if !curated.is_empty() {
                retain(
                    "lookup_curated_entry",
                    json!({"query":form,"limit":2}),
                    json!({"total":curated.len(),"items":curated.iter().take(2).collect::<Vec<_>>()}),
                );
            }
            if !form.chars().any(|character| !character.is_ascii()) {
                continue;
            }
            let patterns: Vec<_> = index
                .grammar
                .iter()
                .filter(|row| {
                    row.as_object().is_some_and(|fields| {
                        fields
                            .values()
                            .any(|value| value.as_str().is_some_and(|text| text.contains(form)))
                    })
                })
                .take(2)
                .collect();
            if !patterns.is_empty() {
                retain(
                    "query_grammar_patterns",
                    json!({"query":form,"limit":2}),
                    json!({"items":patterns}),
                );
            }
        }
        Ok(history)
    }

    pub fn from_history(history: &[ToolMessage]) -> Result<Self> {
        let mut evidence = Self::default();
        let mut calls = BTreeMap::new();
        for message in history {
            if message.role == ToolRole::Assistant {
                for call in &message.tool_calls {
                    calls.insert(call.id.as_str(), call.function.name.as_str());
                }
            }
            if message.role != ToolRole::Tool {
                continue;
            }
            let name = message
                .tool_call_id
                .as_deref()
                .and_then(|key| calls.remove(key))
                .ok_or_else(|| invalid("uncorrelated editorial tool evidence"))?;
            let content = message
                .content
                .as_deref()
                .ok_or_else(|| invalid("missing editorial tool evidence"))?;
            let value: Value =
                serde_json::from_str(content).map_err(|error| invalid(error.to_string()))?;
            if ToolRejection::is_result(&value) {
                evidence.rejected_calls += 1;
                tracing::debug!(
                    tool = name,
                    "Excluding rejected lookup from editorial evidence"
                );
                continue;
            }
            evidence.tools.insert(name.to_owned());
            let items = value["items"].as_array();
            match name {
                "lookup_source" => {
                    for record in items.into_iter().flatten() {
                        evidence.add_source(record)?;
                    }
                }
                "get_source_record" => {
                    if !value["record"].is_null() {
                        evidence.add_source(&value["record"])?;
                    }
                }
                "query_categories" => {
                    for category in items.into_iter().flatten() {
                        evidence.categories.insert(
                            id(&category["id"])
                                .ok_or_else(|| invalid("category result lacks identity"))?,
                        );
                    }
                }
                "query_grammar_patterns" => {
                    for pattern in items.into_iter().flatten() {
                        evidence.grammar.insert(
                            id(&pattern["id"])
                                .ok_or_else(|| invalid("grammar result lacks identity"))?,
                        );
                    }
                }
                "lookup_curated_entry" => {}
                _ => return Err(invalid("unexpected editorial tool in evidence history")),
            }
            tracing::debug!(tool = name, item_count = ?value["items"].as_array().map(Vec::len),
                result_bytes = content.len(), "Retaining correlated editorial evidence");
            evidence.results.push(RetrievedEvidence {
                tool: name.to_owned(),
                result: value,
            });
        }
        if !calls.is_empty() {
            return Err(invalid("unfinished editorial tool evidence"));
        }
        if evidence.results.is_empty() && evidence.rejected_calls == 0 {
            return Err(invalid(
                "editorial research returned no correlated tool evidence",
            ));
        }
        Ok(evidence)
    }

    fn add_source(&mut self, record: &Value) -> Result<()> {
        let snapshot =
            id(&record["snapshot_id"]).ok_or_else(|| invalid("source result lacks snapshot ID"))?;
        let ordinal =
            id(&record["record_id"]).ok_or_else(|| invalid("source result lacks record ID"))?;
        self.sources.insert((snapshot, ordinal));
        Ok(())
    }

    pub fn category_ids(&self) -> &BTreeSet<u32> {
        &self.categories
    }

    pub fn grammar_ids(&self) -> &BTreeSet<u32> {
        &self.grammar
    }

    pub fn source_ids(&self) -> &BTreeSet<(u32, u32)> {
        &self.sources
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use zipeek_ai_client::{CalledFunction, ToolCall, ToolType};

    #[test]
    fn curated_lookup_alone_is_valid_supplementary_evidence() {
        let mut call = ToolMessage::text(
            ToolRole::Assistant,
            "Unverified model prose must not become evidence.",
        );
        call.tool_calls.push(ToolCall {
            id: "curated-1".into(),
            kind: ToolType::Function,
            function: CalledFunction {
                name: "lookup_curated_entry".into(),
                arguments: r#"{"query":"免"}"#.into(),
            },
        });
        let data = json!({"total":0,"offset":0,"next_offset":null,"items":[]});
        let result = ToolMessage::result("curated-1", data.to_string());
        let evidence = Evidence::from_history(&[call, result]).unwrap();
        assert_eq!(
            evidence.tools,
            BTreeSet::from(["lookup_curated_entry".to_owned()])
        );
        assert_eq!(
            serde_json::to_value(&evidence.results).unwrap(),
            json!([
                {"tool":"lookup_curated_entry","result":data}
            ])
        );
        assert!(evidence.sources.is_empty());
        assert!(evidence.categories.is_empty());
        assert!(evidence.grammar.is_empty());
    }

    #[test]
    fn retrieves_only_correlated_identities() {
        let mut call = ToolMessage::text(ToolRole::Assistant, "");
        call.tool_calls.push(ToolCall {
            id: "source-1".into(),
            kind: ToolType::Function,
            function: CalledFunction {
                name: "get_source_record".into(),
                arguments: "{}".into(),
            },
        });
        let result = ToolMessage::result(
            "source-1",
            json!({"record":{"snapshot_id":3,"record_id":12}}).to_string(),
        );
        let evidence = Evidence::from_history(&[call, result]).unwrap();
        assert!(evidence.sources.contains(&(3, 12)));
        assert!(!evidence.sources.contains(&(3, 13)));
        assert!(Evidence::from_history(&[]).is_err());
    }

    #[test]
    fn rejected_source_lookup_cannot_supply_editorial_evidence() {
        let mut call = ToolMessage::text(ToolRole::Assistant, "");
        call.tool_calls.push(ToolCall {
            id: "curated-1".into(),
            kind: ToolType::Function,
            function: CalledFunction {
                name: "lookup_curated_entry".into(),
                arguments: r#"{"query":"丏"}"#.into(),
            },
        });
        call.tool_calls.push(ToolCall {
            id: "source-1".into(),
            kind: ToolType::Function,
            function: CalledFunction {
                name: "lookup_source".into(),
                arguments: r#"{"snapshot_id":1,"limit":1}"#.into(),
            },
        });
        let curated = ToolMessage::result("curated-1", json!({"total":0,"items":[]}).to_string());
        let rejection = ToolMessage::result(
            "source-1",
            ToolRejection::InvalidArguments("Supply a written form or Pinyin".into())
                .to_result()
                .to_string(),
        );
        let evidence = Evidence::from_history(&[call, curated, rejection]).unwrap();
        assert_eq!(evidence.rejected_calls, 1);
        assert_eq!(evidence.results.len(), 1);
        assert!(evidence.sources.is_empty());
        assert_eq!(
            evidence.tools,
            BTreeSet::from(["lookup_curated_entry".to_owned()])
        );
    }
}
