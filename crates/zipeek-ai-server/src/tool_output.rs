use std::collections::BTreeSet;
use zipeek_ai_core::ToolCall as ZipeekAiCoreToolCall;
use zipeek_ai_core::{GenerationRequest, ToolChoice};
use zipeek_ai_protocol::tool_calling::{
    CalledFunction, MAX_TOOL_ARGUMENT_BYTES, MAX_TOOL_CALLS, ToolCall, ToolFinishReason,
    ToolMessage, ToolRole, ToolTurn, ToolType,
};

#[derive(Default)]
pub struct ToolOutput {
    pub calls: Vec<ToolCall>,
    pub bytes: usize,
    names: BTreeSet<String>,
    history_ids: BTreeSet<String>,
    choice: Option<ToolChoice>,
}

impl ToolOutput {
    pub fn new(request: &GenerationRequest) -> Self {
        Self {
            calls: vec![],
            bytes: 0,
            names: request.tools.iter().map(|tool| tool.name.clone()).collect(),
            history_ids: request
                .messages
                .iter()
                .flat_map(|message| &message.tool_calls)
                .map(|call| call.id.clone())
                .collect(),
            choice: Some(request.tool_choice.clone()),
        }
    }

    pub fn accept(&mut self, calls: Vec<ZipeekAiCoreToolCall>) -> Result<(), &'static str> {
        let choice = self
            .choice
            .as_ref()
            .ok_or("backend emitted unrequested tool calls")?;
        if !self.calls.is_empty() || calls.is_empty() || matches!(choice, ToolChoice::None) {
            return Err("backend emitted invalid or repeated tool calls");
        }
        if calls.len() > MAX_TOOL_CALLS
            || calls.iter().any(|call| {
                call.arguments.len() > MAX_TOOL_ARGUMENT_BYTES
                    || call.id.len() > 128
                    || call.name.len() > 64
            })
        {
            return Err("backend emitted malformed tool calls");
        }
        let calls = calls
            .into_iter()
            .map(|call| ToolCall {
                id: call.id,
                kind: ToolType::Function,
                function: CalledFunction {
                    name: call.name,
                    arguments: call.arguments,
                },
            })
            .collect::<Vec<_>>();
        let turn = ToolTurn {
            message: ToolMessage {
                role: ToolRole::Assistant,
                content: None,
                tool_calls: calls,
                tool_call_id: None,
            },
            finish_reason: ToolFinishReason::ToolCalls,
        };
        turn.validate()
            .map_err(|_| "backend emitted malformed tool calls")?;
        let calls = turn.message.tool_calls;
        for call in &calls {
            if !self.names.contains(&call.function.name)
                || matches!(choice, ToolChoice::Function(name) if name != &call.function.name)
                || self.history_ids.contains(&call.id)
            {
                return Err("backend emitted an unknown, prohibited or reused tool call");
            }
        }
        self.bytes = serde_json::to_vec(&calls)
            .map_err(|_| "cannot encode backend tool calls")?
            .len();
        self.calls = calls;
        Ok(())
    }

    pub fn finish_error(&self) -> Option<&'static str> {
        if self.calls.is_empty()
            && self.choice.as_ref().is_some_and(|choice| {
                matches!(choice, ToolChoice::Required | ToolChoice::Function(_))
            })
        {
            Some("model did not honor required tool choice")
        } else {
            None
        }
    }

    pub fn finish_reason(&self) -> &'static str {
        if self.calls.is_empty() {
            "stop"
        } else {
            "tool_calls"
        }
    }
}
