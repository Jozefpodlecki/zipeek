use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use zipeek_ai_client::{ToolMessage, ToolRole};
use zipeek_ai_tools::ToolRejection;

use crate::error::Result;
use super::super::proposal::invalid;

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
    value.as_u64().and_then(|id| u32::try_from(id).ok())
        .or_else(|| value.as_str().and_then(|id| id.parse().ok()))
}

impl Evidence {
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
            let name = message.tool_call_id.as_deref().and_then(|key| calls.remove(key))
                .ok_or_else(|| invalid("uncorrelated editorial tool evidence"))?;
            let content = message.content.as_deref().ok_or_else(|| invalid("missing editorial tool evidence"))?;
            let value: Value = serde_json::from_str(content).map_err(|error| invalid(error.to_string()))?;
            if ToolRejection::is_result(&value) {
                evidence.rejected_calls += 1;
                tracing::debug!(tool = name, "Excluding rejected lookup from editorial evidence");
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
                        evidence.categories.insert(id(&category["id"]).ok_or_else(|| invalid("category result lacks identity"))?);
                    }
                }
                "query_grammar_patterns" => {
                    for pattern in items.into_iter().flatten() {
                        evidence.grammar.insert(id(&pattern["id"]).ok_or_else(|| invalid("grammar result lacks identity"))?);
                    }
                }
                "lookup_curated_entry" => {}
                _ => return Err(invalid("unexpected editorial tool in evidence history")),
            }
            tracing::debug!(tool = name, item_count = ?value["items"].as_array().map(Vec::len),
                result_bytes = content.len(), "Retaining correlated editorial evidence");
            evidence.results.push(RetrievedEvidence { tool: name.to_owned(), result: value });
        }
        if !calls.is_empty() {
            return Err(invalid("unfinished editorial tool evidence"));
        }
        if evidence.results.is_empty() {
            return Err(invalid("editorial research returned no correlated tool evidence"));
        }
        Ok(evidence)
    }

    fn add_source(&mut self, record: &Value) -> Result<()> {
        let snapshot = id(&record["snapshot_id"]).ok_or_else(|| invalid("source result lacks snapshot ID"))?;
        let ordinal = id(&record["record_id"]).ok_or_else(|| invalid("source result lacks record ID"))?;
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
        let mut call = ToolMessage::text(ToolRole::Assistant, "Unverified model prose must not become evidence.");
        call.tool_calls.push(ToolCall {
            id: "curated-1".into(), kind: ToolType::Function,
            function: CalledFunction { name: "lookup_curated_entry".into(), arguments: r#"{"query":"免"}"#.into() },
        });
        let data = json!({"total":0,"offset":0,"next_offset":null,"items":[]});
        let result = ToolMessage::result("curated-1", data.to_string());
        let evidence = Evidence::from_history(&[call, result]).unwrap();
        assert_eq!(evidence.tools, BTreeSet::from(["lookup_curated_entry".to_owned()]));
        assert_eq!(serde_json::to_value(&evidence.results).unwrap(), json!([
            {"tool":"lookup_curated_entry","result":data}
        ]));
        assert!(evidence.sources.is_empty());
        assert!(evidence.categories.is_empty());
        assert!(evidence.grammar.is_empty());
    }

    #[test]
    fn retrieves_only_correlated_identities() {
        let mut call = ToolMessage::text(ToolRole::Assistant, "");
        call.tool_calls.push(ToolCall { id:"source-1".into(),kind:ToolType::Function,function:CalledFunction{name:"get_source_record".into(),arguments:"{}".into()} });
        let result = ToolMessage::result("source-1", json!({"record":{"snapshot_id":3,"record_id":12}}).to_string());
        let evidence = Evidence::from_history(&[call,result]).unwrap();
        assert!(evidence.sources.contains(&(3,12)));
        assert!(!evidence.sources.contains(&(3,13)));
        assert!(Evidence::from_history(&[]).is_err());
    }

    #[test]
    fn rejected_source_lookup_cannot_supply_editorial_evidence() {
        let mut call = ToolMessage::text(ToolRole::Assistant, "");
        call.tool_calls.push(ToolCall {
            id: "curated-1".into(), kind: ToolType::Function,
            function: CalledFunction { name: "lookup_curated_entry".into(), arguments: r#"{"query":"丏"}"#.into() },
        });
        call.tool_calls.push(ToolCall {
            id: "source-1".into(), kind: ToolType::Function,
            function: CalledFunction { name: "lookup_source".into(), arguments: r#"{"snapshot_id":1,"limit":1}"#.into() },
        });
        let curated = ToolMessage::result("curated-1", json!({"total":0,"items":[]}).to_string());
        let rejection = ToolMessage::result("source-1", ToolRejection::InvalidArguments("Supply a written form or Pinyin".into()).to_result().to_string());
        let evidence = Evidence::from_history(&[call, curated, rejection]).unwrap();
        assert_eq!(evidence.rejected_calls, 1);
        assert_eq!(evidence.results.len(), 1);
        assert!(evidence.sources.is_empty());
        assert_eq!(evidence.tools, BTreeSet::from(["lookup_curated_entry".to_owned()]));
    }

}
