use mistralrs::ToolChoice as MistralrsToolChoice;
use mistralrs::{
    CalledFunction, Constraint, RequestBuilder, TextMessageRole, Tool, ToolCallResponse, ToolCallType,
};
use serde_json::Value;
use zipeek_ai_core::{
    ChatRole, GenerationError, GenerationFormat, GenerationRequest, ReasoningMode, ToolChoice,
};

use crate::contract_schema::schema_for;

pub fn build_request(request: GenerationRequest) -> Result<RequestBuilder, GenerationError> {
    request.validate()?;
    let mut builder = RequestBuilder::new().with_truncate_sequence(false);
    let tools = request
        .tools
        .iter()
        .map(|tool| {
            let parameters: Value = serde_json::from_str(&tool.parameters)
                .map_err(|_| GenerationError::InvalidRequest("tool schema is not JSON"))?;
            serde_json::from_value::<Tool>(serde_json::json!({
                "type": "function",
                "function": {
                    "name": tool.name,
                    "description": tool.description,
                    "parameters": parameters,
                    "strict": tool.strict,
                }
            }))
            .map_err(|error| GenerationError::Backend(error.to_string()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let choice = match &request.tool_choice {
        ToolChoice::Auto => MistralrsToolChoice::Auto,
        ToolChoice::None => MistralrsToolChoice::None,
        ToolChoice::Required => MistralrsToolChoice::Required,
        ToolChoice::Function(name) => MistralrsToolChoice::Tool(
            tools
                .iter()
                .find(|tool| &tool.function.name == name)
                .cloned()
                .ok_or(GenerationError::InvalidRequest(
                    "selected tool is not registered",
                ))?,
        ),
    };
    if !tools.is_empty() {
        builder = builder.set_tools(tools).set_tool_choice(choice);
    }
    for message in request.messages {
        if message.role == ChatRole::Tool {
            builder = builder.add_tool_message(
                message.content,
                message
                    .tool_call_id
                    .ok_or(GenerationError::InvalidRequest("missing tool call ID"))?,
            );
            continue;
        }
        let role = match message.role {
            ChatRole::System => TextMessageRole::System,
            ChatRole::User => TextMessageRole::User,
            ChatRole::Assistant => TextMessageRole::Assistant,
            ChatRole::Tool => return Err(GenerationError::InvalidRequest("invalid tool role")),
        };
        if message.tool_calls.is_empty() {
            builder = builder.add_message(role, message.content);
        } else {
            let calls = message
                .tool_calls
                .into_iter()
                .enumerate()
                .map(|(index, call)| ToolCallResponse {
                    index,
                    id: call.id,
                    tp: ToolCallType::Function,
                    function: CalledFunction {
                        name: call.name,
                        arguments: call.arguments,
                    },
                })
                .collect();
            builder = builder.add_message_with_tool_call(role, message.content, calls);
        }
    }
    builder = if request.options.temperature == 0.0 {
        builder.set_deterministic_sampler()
    } else {
        builder.set_sampler_temperature(request.options.temperature as f64)
    }
    .set_sampler_max_len(request.options.max_output_tokens as usize);
    builder = match request.options.reasoning {
        ReasoningMode::Auto => builder,
        ReasoningMode::Disabled => builder.enable_thinking(false),
        ReasoningMode::Enabled => builder.enable_thinking(true),
    };
    if let Some(schema) = schema_for(&request.format) {
        builder = builder.set_constraint(Constraint::JsonSchema(schema));
    } else if matches!(request.format, GenerationFormat::JsonSchema { .. }) {
        return Err(GenerationError::InvalidRequest(
            "invalid custom JSON schema",
        ));
    }
    Ok(builder)
}
