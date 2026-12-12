use fmt::Display;
use fmt::Formatter;
use fmt::Result as FmtResult;
#[cfg(test)]
mod tests;
mod validation;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{error::Error, fmt};
pub use validation::{validate_conversation, validate_tools};

pub const MAX_TOOL_ARGUMENT_BYTES: usize = 64 * 1024;
pub const MAX_TOOL_CALLS: usize = 16;
pub const MAX_TOOL_CONTEXT_BYTES: usize = 256 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolContractError(pub &'static str);

impl Display for ToolContractError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str(self.0)
    }
}

impl Error for ToolContractError {}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ToolType {
    Function,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FunctionDefinition {
    pub name: String,
    pub description: String,
    pub parameters: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ToolDefinition {
    #[serde(rename = "type")]
    pub kind: ToolType,
    pub function: FunctionDefinition,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ToolMode {
    #[default]
    Auto,
    None,
    Required,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FunctionName {
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum ToolChoice {
    Mode(ToolMode),
    Function {
        #[serde(rename = "type")]
        kind: ToolType,
        function: FunctionName,
    },
}

impl Default for ToolChoice {
    fn default() -> Self {
        Self::Mode(ToolMode::Auto)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CalledFunction {
    pub name: String,
    pub arguments: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: ToolType,
    pub function: CalledFunction,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ToolRole {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ToolMessage {
    pub role: ToolRole,
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCall>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl ToolMessage {
    pub fn text(role: ToolRole, content: impl Into<String>) -> Self {
        Self {
            role,
            content: Some(content.into()),
            tool_calls: vec![],
            tool_call_id: None,
        }
    }

    pub fn result(id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: ToolRole::Tool,
            content: Some(content.into()),
            tool_calls: vec![],
            tool_call_id: Some(id.into()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ToolFinishReason {
    Stop,
    ToolCalls,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolTurn {
    pub message: ToolMessage,
    pub finish_reason: ToolFinishReason,
}

impl ToolTurn {
    pub fn validate(&self) -> Result<(), ToolContractError> {
        if self.message.role != ToolRole::Assistant || self.message.tool_call_id.is_some() {
            return Err(ToolContractError("completion must be an assistant message"));
        }
        match self.finish_reason {
            ToolFinishReason::ToolCalls if self.message.tool_calls.is_empty() => {
                Err(ToolContractError("tool completion contains no calls"))
            }
            ToolFinishReason::Stop if !self.message.tool_calls.is_empty() => Err(
                ToolContractError("tool calls require tool_calls finish reason"),
            ),
            ToolFinishReason::Stop
                if self
                    .message
                    .content
                    .as_deref()
                    .is_none_or(|text| text.trim().is_empty()) =>
            {
                Err(ToolContractError("final completion contains no text"))
            }
            _ => validation::validate_calls(&self.message.tool_calls),
        }
    }
}
