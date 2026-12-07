use crate::{ChatRole, GenerationError, GenerationFormat, GenerationRequest};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub parameters: String,
    pub strict: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ToolChoice {
    #[default]
    Auto,
    None,
    Required,
    Function(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolSupport {
    Unsupported,
    Unverified,
    Supported,
}

fn invalid(reason: &'static str) -> GenerationError {
    GenerationError::InvalidRequest(reason)
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

pub(super) fn validate(request: &GenerationRequest) -> Result<(), GenerationError> {
    if request.messages.is_empty() || request.messages.len() > 128 {
        return Err(invalid("conversation size is outside limits"));
    }
    if !request.tools.is_empty() && request.format != GenerationFormat::Text {
        return Err(GenerationError::UnsupportedCapability(
            "tools and constrained final output require separate turns".into(),
        ));
    }
    let mut names = BTreeSet::new();
    let mut bytes = 0usize;
    for tool in &request.tools {
        bytes =
            bytes.saturating_add(tool.name.len() + tool.description.len() + tool.parameters.len());
        if !valid_name(&tool.name)
            || !names.insert(&tool.name)
            || tool.description.len() > 4096
            || bytes > 65536
        {
            return Err(invalid("invalid, duplicate or oversized tool definition"));
        }
    }
    if request.tools.len() > 32
        || matches!(&request.tool_choice, ToolChoice::Required) && names.is_empty()
        || matches!(&request.tool_choice, ToolChoice::Function(name) if !names.contains(name))
    {
        return Err(invalid("tool choice requires registered tools"));
    }
    let mut seen = BTreeSet::new();
    let mut pending = BTreeSet::new();
    bytes = 0;
    for message in &request.messages {
        bytes = bytes.saturating_add(
            message.content.len() + message.tool_call_id.as_ref().map_or(0, String::len),
        );
        if message.role == ChatRole::Tool {
            if !message.tool_calls.is_empty()
                || !message
                    .tool_call_id
                    .as_ref()
                    .is_some_and(|id| pending.remove(id))
            {
                return Err(invalid("tool result must correlate with a pending call"));
            }
        } else {
            if !pending.is_empty() || message.tool_call_id.is_some() {
                return Err(invalid("pending tool calls require results"));
            }
            if message.tool_calls.is_empty() && message.content.trim().is_empty() {
                return Err(invalid("message requires text or assistant calls"));
            }
            if !message.tool_calls.is_empty() && message.role != ChatRole::Assistant
                || message.tool_calls.len() > 16
            {
                return Err(invalid("invalid assistant tool calls"));
            }
            for call in &message.tool_calls {
                bytes =
                    bytes.saturating_add(call.id.len() + call.name.len() + call.arguments.len());
                if call.id.is_empty()
                    || call.id.len() > 128
                    || !valid_name(&call.name)
                    || call.arguments.len() > 65536
                    || !seen.insert(&call.id)
                {
                    return Err(invalid("invalid, duplicate or oversized tool call"));
                }
                pending.insert(&call.id);
            }
        }
        if bytes > 256 * 1024 {
            return Err(invalid("conversation exceeds context byte limit"));
        }
    }
    if !pending.is_empty() {
        return Err(invalid("conversation ends with unresolved tool calls"));
    }
    Ok(())
}
