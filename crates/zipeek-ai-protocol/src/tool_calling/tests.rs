use super::*;
use serde_json::json;

fn tool() -> ToolDefinition {
    ToolDefinition {
        kind: ToolType::Function,
        function: FunctionDefinition {
            name: "lookup".into(),
            description: "Read-only test lookup".into(),
            parameters: json!({"type":"object","properties":{"id":{"type":"integer","minimum":1,"maximum":20}},"required":["id"],"additionalProperties":false}),
            strict: Some(true),
        },
    }
}

fn call() -> ToolCall {
    ToolCall {
        id: "call-1".into(),
        kind: ToolType::Function,
        function: CalledFunction {
            name: "lookup".into(),
            arguments: "{\"id\":2}".into(),
        },
    }
}

#[test]
fn tool_choice_and_nullable_assistant_are_openai_compatible() {
    let required = ToolChoice::Mode(ToolMode::Required);
    assert_eq!(serde_json::to_value(&required).unwrap(), "required");
    let specific: ToolChoice =
        serde_json::from_value(json!({"type":"function","function":{"name":"lookup"}})).unwrap();
    assert!(validate_tools(&[tool()], &specific).is_ok());
    assert!(validate_tools(&[], &required).is_err());
    let turn = ToolTurn {
        message: ToolMessage {
            role: ToolRole::Assistant,
            content: None,
            tool_calls: vec![call()],
            tool_call_id: None,
        },
        finish_reason: ToolFinishReason::ToolCalls,
    };
    assert!(turn.validate().is_ok());
    assert!(serde_json::to_value(&turn.message).unwrap()["content"].is_null());
    let mut wrong = turn;
    wrong.finish_reason = ToolFinishReason::Stop;
    assert!(wrong.validate().is_err());
}

#[test]
fn correlation_rejects_missing_duplicate_reused_and_unexpected_results() {
    let user = ToolMessage::text(ToolRole::User, "Find the entry");
    let assistant = ToolMessage {
        role: ToolRole::Assistant,
        content: None,
        tool_calls: vec![call()],
        tool_call_id: None,
    };
    let result = ToolMessage::result("call-1", "{\"found\":true}");
    assert!(validate_conversation(&[user.clone(), assistant.clone(), result.clone()]).is_ok());
    assert!(validate_conversation(&[user.clone(), assistant.clone()]).is_err());
    assert!(validate_conversation(&[user.clone(), result.clone()]).is_err());
    assert!(
        validate_conversation(&[
            user.clone(),
            assistant.clone(),
            result.clone(),
            result.clone()
        ])
        .is_err()
    );
    assert!(
        validate_conversation(&[user, assistant.clone(), result.clone(), assistant, result])
            .is_err()
    );
}
