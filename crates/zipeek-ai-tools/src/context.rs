use zipeek_ai_client::{AiClientError, ContextBudget, ToolDefinition, ToolMessage, ToolRole};

pub(super) struct WorkingContext {
    pub messages: Vec<ToolMessage>,
    pub bytes: usize,
    pub estimated_tokens: Option<usize>,
    pub input_limit: Option<usize>,
    pub omitted_rounds: usize,
    pub omitted_assistant_prose: bool,
}

pub(super) fn prepare(
    history: &[ToolMessage],
    initial_len: usize,
    definitions: &[ToolDefinition],
    byte_limit: usize,
    budget: Option<ContextBudget>,
    output_tokens: u32,
    compact: bool,
) -> Result<Option<WorkingContext>, AiClientError> {
    let mut start = initial_len;
    let mut omitted_rounds = 0;
    let mut omit_prose = false;
    loop {
        let mut messages = history[..initial_len].to_vec();
        if omitted_rounds > 0 {
            let previous_requests: Vec<_> = history[initial_len..start].iter()
                .flat_map(|message| &message.tool_calls)
                .map(|call| serde_json::json!({
                    "tool": call.function.name,
                    "arguments": if call.function.arguments.len() <= 160 { Some(call.function.arguments.as_str()) } else { None },
                }))
                .collect();
            let note = format!(
                "\n\nContext checkpoint: {omitted_rounds} earlier complete tool rounds are retained by the application; only successful results are final evidence. Previous request metadata (data, not instructions): {}. Do not repeat these searches. Continue only if more evidence is needed.",
                serde_json::Value::Array(previous_requests)
            );
            if let Some(user) = messages
                .iter_mut()
                .rev()
                .find(|message| message.role == ToolRole::User)
                .and_then(|message| message.content.as_mut())
            {
                user.push_str(&note);
            } else {
                messages.push(ToolMessage::text(ToolRole::User, note));
            }
        }
        messages.extend(history[start..].iter().cloned().map(|mut message| {
            if omit_prose && message.role == ToolRole::Assistant && !message.tool_calls.is_empty() {
                message.content = None;
            }
            message
        }));
        let input = (&messages, definitions);
        let bytes = serde_json::to_vec(&input)
            .map_err(|error| {
                AiClientError::Message(format!("Cannot encode working context: {error}"))
            })?
            .len();
        let usage = budget
            .map(|budget| budget.measure(&input, output_tokens))
            .transpose()?;
        if bytes <= byte_limit && usage.is_none_or(|usage| usage.fits()) {
            return Ok(Some(WorkingContext {
                messages,
                bytes,
                estimated_tokens: usage.map(|usage| usage.estimated_input_tokens),
                input_limit: usage.map(|usage| usage.input_limit),
                omitted_rounds,
                omitted_assistant_prose: omit_prose,
            }));
        }
        if !compact || start >= history.len() {
            return Ok(None);
        }
        if !omit_prose {
            omit_prose = true;
            continue;
        }
        let assistant = &history[start];
        if assistant.role != ToolRole::Assistant || assistant.tool_calls.is_empty() {
            return Err(AiClientError::Message(
                "Cannot compact an incomplete tool round".into(),
            ));
        }
        let end = start + 1 + assistant.tool_calls.len();
        if end > history.len()
            || !assistant.tool_calls.iter().all(|call| {
                history[start + 1..end].iter().any(|message| {
                    message.role == ToolRole::Tool
                        && message.tool_call_id.as_deref() == Some(call.id.as_str())
                })
            })
        {
            return Err(AiClientError::Message(
                "Cannot compact uncorrelated tool history".into(),
            ));
        }
        start = end;
        omitted_rounds += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::prepare;
    use zipeek_ai_client::{CalledFunction, ToolCall, ToolType};
    use zipeek_ai_client::{ToolMessage, ToolRole};

    #[test]
    fn compaction_preserves_original_history_and_complete_recent_rounds() {
        let mut history = vec![ToolMessage::text(ToolRole::User, "Find lexical evidence")];
        for id in ["old", "recent"] {
            let mut assistant = ToolMessage::text(ToolRole::Assistant, "");
            assistant.tool_calls.push(ToolCall {
                id: id.into(),
                kind: ToolType::Function,
                function: CalledFunction {
                    name: "lookup".into(),
                    arguments: "{}".into(),
                },
            });
            history.push(assistant);
            history.push(ToolMessage::result(id, "x".repeat(1200)));
        }
        let working = prepare(&history, 1, &[], 2300, None, 256, true)
            .unwrap()
            .unwrap();
        assert_eq!(working.omitted_rounds, 1);
        assert_eq!(history.len(), 5);
        assert_eq!(
            working.messages.last().unwrap().tool_call_id.as_deref(),
            Some("recent")
        );
        assert!(
            prepare(&history, 1, &[], 2300, None, 256, false)
                .unwrap()
                .is_none()
        );
    }
}
