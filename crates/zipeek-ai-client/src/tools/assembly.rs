use crate::AiClientError;
use serde::Deserialize;
use std::collections::BTreeMap;
use zipeek_ai_protocol::tool_calling::{
    CalledFunction, MAX_TOOL_ARGUMENT_BYTES, MAX_TOOL_CALLS, ToolCall, ToolType,
};

#[derive(Deserialize, Default)]
pub struct FunctionDelta {
    pub name: Option<String>,
    pub arguments: Option<String>,
}

#[derive(Deserialize)]
pub struct ToolCallDelta {
    pub index: usize,
    pub id: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<ToolType>,
    #[serde(default)]
    pub function: FunctionDelta,
}

#[derive(Default)]
struct PartialCall {
    id: Option<String>,
    name: String,
    arguments: String,
    kind: Option<ToolType>,
}

#[derive(Default)]
pub struct ToolCallAccumulator {
    calls: BTreeMap<usize, PartialCall>,
}

impl ToolCallAccumulator {
    pub fn push(&mut self, delta: ToolCallDelta) -> Result<(), AiClientError> {
        if delta.index >= MAX_TOOL_CALLS {
            return Err(AiClientError::Message(
                "AI returned too many tool calls".into(),
            ));
        }
        let call = self.calls.entry(delta.index).or_default();
        if let Some(id) = delta.id {
            if id.is_empty() || id.len() > 128 || call.id.as_ref().is_some_and(|known| known != &id)
            {
                return Err(AiClientError::Message(
                    "AI changed or exceeded a streamed tool-call ID".into(),
                ));
            }
            call.id = Some(id);
        }
        if let Some(kind) = delta.kind {
            call.kind = Some(kind);
        }
        if let Some(name) = delta.function.name {
            if call.name.len().saturating_add(name.len()) > 64 {
                return Err(AiClientError::Message(
                    "AI streamed an oversized tool name".into(),
                ));
            }
            call.name.push_str(&name);
        }
        if let Some(arguments) = delta.function.arguments {
            if call.arguments.len().saturating_add(arguments.len()) > MAX_TOOL_ARGUMENT_BYTES {
                return Err(AiClientError::Message(
                    "AI streamed oversized tool arguments".into(),
                ));
            }
            call.arguments.push_str(&arguments);
        }
        Ok(())
    }

    pub fn finish(self) -> Result<Vec<ToolCall>, AiClientError> {
        self.calls
            .into_iter()
            .enumerate()
            .map(|(expected, (index, call))| {
                if expected != index {
                    return Err(AiClientError::Message(
                        "AI returned noncontiguous tool-call indices".into(),
                    ));
                }
                Ok(ToolCall {
                    id: call.id.ok_or_else(|| {
                        AiClientError::Message("AI omitted a tool-call ID".into())
                    })?,
                    kind: call.kind.ok_or_else(|| {
                        AiClientError::Message("AI omitted the function tool type".into())
                    })?,
                    function: CalledFunction {
                        name: call.name,
                        arguments: call.arguments,
                    },
                })
            })
            .collect()
    }
}
