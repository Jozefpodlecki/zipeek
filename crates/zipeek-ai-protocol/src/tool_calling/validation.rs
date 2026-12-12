use super::{
    MAX_TOOL_ARGUMENT_BYTES, MAX_TOOL_CALLS, MAX_TOOL_CONTEXT_BYTES, ToolCall, ToolChoice,
    ToolContractError, ToolDefinition, ToolMessage, ToolMode, ToolRole,
};
use serde_json::Value;
use std::collections::BTreeSet;

fn valid_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

pub fn validate_tools(
    tools: &[ToolDefinition],
    choice: &ToolChoice,
) -> Result<(), ToolContractError> {
    if tools.len() > 32 {
        return Err(ToolContractError("too many registered tools"));
    }
    let mut names = BTreeSet::new();
    let mut bytes = 0;
    for tool in tools {
        let function = &tool.function;
        if !valid_name(&function.name) || !names.insert(function.name.as_str()) {
            return Err(ToolContractError(
                "invalid or duplicate registered tool name",
            ));
        }
        bytes += function.name.len()
            + function.description.len()
            + function.parameters.to_string().len();
        if bytes > MAX_TOOL_ARGUMENT_BYTES || function.description.len() > 4096 {
            return Err(ToolContractError("tool definitions exceed size limit"));
        }
        if function
            .parameters
            .get("type")
            .and_then(|kind| kind.as_str())
            != Some("object")
        {
            return Err(ToolContractError("tool arguments require an object schema"));
        }
    }
    match choice {
        ToolChoice::Mode(ToolMode::Required) if tools.is_empty() => Err(ToolContractError(
            "required tool choice needs registered tools",
        )),
        ToolChoice::Function { function, .. } if !names.contains(function.name.as_str()) => {
            Err(ToolContractError("selected tool is not registered"))
        }
        _ => Ok(()),
    }
}

pub(super) fn validate_calls(calls: &[ToolCall]) -> Result<(), ToolContractError> {
    if calls.len() > MAX_TOOL_CALLS {
        return Err(ToolContractError("too many tool calls"));
    }
    let mut ids = BTreeSet::new();
    for call in calls {
        if call.id.is_empty()
            || call.id.len() > 128
            || !ids.insert(&call.id)
            || !valid_name(&call.function.name)
            || call.function.arguments.len() > MAX_TOOL_ARGUMENT_BYTES
        {
            return Err(ToolContractError(
                "invalid, duplicate or oversized tool call",
            ));
        }
        let value: Value = serde_json::from_str(&call.function.arguments)
            .map_err(|_| ToolContractError("tool arguments are not valid JSON"))?;
        if !value.is_object() {
            return Err(ToolContractError("tool arguments must be a JSON object"));
        }
    }
    Ok(())
}

pub fn validate_conversation(messages: &[ToolMessage]) -> Result<(), ToolContractError> {
    if messages.is_empty() || messages.len() > 128 {
        return Err(ToolContractError("conversation size is outside limits"));
    }
    let bytes = serde_json::to_vec(messages)
        .map_err(|_| ToolContractError("cannot encode conversation"))?
        .len();
    if bytes > MAX_TOOL_CONTEXT_BYTES {
        return Err(ToolContractError("conversation exceeds context byte limit"));
    }
    let mut seen = BTreeSet::new();
    let mut pending = BTreeSet::new();
    for message in messages {
        if message.role == ToolRole::Tool {
            if !message.tool_calls.is_empty()
                || message.content.is_none()
                || !message
                    .tool_call_id
                    .as_ref()
                    .is_some_and(|id| pending.remove(id))
            {
                return Err(ToolContractError(
                    "tool result does not correlate with a pending call",
                ));
            }
            continue;
        }
        if !pending.is_empty() || message.tool_call_id.is_some() {
            return Err(ToolContractError(
                "pending tool calls must have exactly one result each",
            ));
        }
        if !message.tool_calls.is_empty() {
            if message.role != ToolRole::Assistant {
                return Err(ToolContractError("only assistant messages can call tools"));
            }
            validate_calls(&message.tool_calls)?;
            for call in &message.tool_calls {
                if !seen.insert(&call.id) {
                    return Err(ToolContractError("tool-call ID was reused"));
                }
                pending.insert(&call.id);
            }
        } else if message
            .content
            .as_deref()
            .is_none_or(|text| text.trim().is_empty())
        {
            return Err(ToolContractError(
                "message requires text or assistant tool calls",
            ));
        }
    }
    if !pending.is_empty() {
        return Err(ToolContractError(
            "conversation ends with unresolved tool calls",
        ));
    }
    Ok(())
}
