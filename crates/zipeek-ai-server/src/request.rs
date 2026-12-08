use crate::contract_schema::named_format;
use crate::contract_schema::schema_for;

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zipeek_ai_core::{
    ChatMessage, ChatRole, GenerationFormat, GenerationOptions, GenerationRequest, ReasoningMode,
};
use zipeek_ai_protocol::realtime::RealtimeReasoningMode;
use zipeek_ai_protocol::tool_calling::{
    ToolCall, ToolChoice, ToolDefinition, ToolMessage, ToolMode, ToolRole, validate_conversation,
    validate_tools,
};

#[derive(Deserialize)]
pub(super) struct CompletionRequest {
    model: String,
    messages: Vec<RequestMessage>,
    #[serde(default)]
    stream: bool,
    temperature: Option<f32>,
    #[serde(default)]
    reasoning: RealtimeReasoningMode,
    max_tokens: Option<u32>,
    max_completion_tokens: Option<u32>,
    response_format: Option<Value>,
    tools: Option<Vec<ToolDefinition>>,
    tool_choice: Option<ToolChoice>,
}

#[derive(Deserialize)]
struct RequestMessage {
    role: String,
    content: Option<String>,
    #[serde(default)]
    tool_calls: Vec<ToolCall>,
    tool_call_id: Option<String>,
}

#[derive(Serialize)]
struct ApiError {
    error: ApiErrorBody,
}

#[derive(Serialize)]
struct ApiErrorBody {
    message: String,
    #[serde(rename = "type")]
    kind: &'static str,
}

pub(super) fn rejection(status: StatusCode, message: impl Into<String>) -> Response {
    (
        status,
        Json(ApiError {
            error: ApiErrorBody {
                message: message.into(),
                kind: "invalid_request_error",
            },
        }),
    )
        .into_response()
}

fn valid_structured_format(value: &Value, name: &str, schema: &Value) -> bool {
    value.get("type").and_then(Value::as_str) == Some("json_schema")
        && value
            .get("json_schema")
            .and_then(Value::as_object)
            .is_some_and(|format| {
                format.get("name").and_then(Value::as_str) == Some(name)
                    && format.get("strict").and_then(Value::as_bool) == Some(true)
                    && format.get("schema") == Some(schema)
            })
}

pub(super) fn validate_request(
    raw: CompletionRequest,
    model: &str,
) -> Result<(GenerationRequest, bool), String> {
    if raw.model != model {
        return Err(format!("model unavailable: {}", raw.model));
    }
    let tools = raw.tools.as_deref().unwrap_or_default();
    let choice = raw.tool_choice.as_ref().cloned().unwrap_or_default();
    validate_tools(tools, &choice).map_err(|error| error.to_string())?;
    let format = match raw.response_format.as_ref() {
        None => GenerationFormat::Text,
        Some(value) if value.get("type").and_then(Value::as_str) == Some("text") => {
            GenerationFormat::Text
        }
        Some(value) => {
            let name = value
                .get("json_schema")
                .and_then(|schema| schema.get("name"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            if let Some(format) = named_format(name) {
                let expected = schema_for(&format)
                    .ok_or_else(|| "unsupported structured output format".to_owned())?;
                if !valid_structured_format(value, name, &expected) {
                    return Err("response_format does not match the required strict schema".into());
                }
                format
            } else {
                // Custom schemas are owned by the calling application, not the inference server.
                // Preserve exact contracts for all reserved built-in names.
                if name.is_empty()
                    || name.len() > 64
                    || !name
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
                {
                    return Err("invalid response_format schema name".into());
                }
                let schema = value
                    .get("json_schema")
                    .and_then(|format| format.get("schema"))
                    .ok_or_else(|| "response_format requires a schema".to_owned())?;
                if !valid_structured_format(value, name, schema)
                    || schema.get("type").and_then(Value::as_str) != Some("object")
                {
                    return Err("response_format requires a strict object schema".into());
                }
                zipeek_ai_protocol::json_schema::validate_schema(schema)
                    .map_err(|error| format!("response_format: {error}"))?;
                GenerationFormat::JsonSchema {
                    name: name.to_owned(),
                    schema_json: schema.to_string(),
                }
            }
        }
    };
    let wire_messages = raw
        .messages
        .into_iter()
        .map(|message| {
            let role = match message.role.as_str() {
                "system" => ToolRole::System,
                "user" => ToolRole::User,
                "assistant" => ToolRole::Assistant,
                "tool" => ToolRole::Tool,
                _ => return Err(format!("unsupported message role: {}", message.role)),
            };
            Ok(ToolMessage {
                role,
                content: message.content,
                tool_calls: message.tool_calls,
                tool_call_id: message.tool_call_id,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    validate_conversation(&wire_messages).map_err(|error| error.to_string())?;
    let messages = wire_messages
        .into_iter()
        .map(|message| ChatMessage {
            role: match message.role {
                ToolRole::System => ChatRole::System,
                ToolRole::User => ChatRole::User,
                ToolRole::Assistant => ChatRole::Assistant,
                ToolRole::Tool => ChatRole::Tool,
            },
            content: message.content.unwrap_or_default(),
            tool_calls: message
                .tool_calls
                .into_iter()
                .map(|call| zipeek_ai_core::ToolCall {
                    id: call.id,
                    name: call.function.name,
                    arguments: call.function.arguments,
                })
                .collect(),
            tool_call_id: message.tool_call_id,
        })
        .collect();
    let tools = tools
        .iter()
        .map(|tool| zipeek_ai_core::ToolDefinition {
            name: tool.function.name.clone(),
            description: tool.function.description.clone(),
            parameters: tool.function.parameters.to_string(),
            strict: tool.function.strict,
        })
        .collect();
    let tool_choice = match choice {
        ToolChoice::Mode(ToolMode::Auto) => zipeek_ai_core::ToolChoice::Auto,
        ToolChoice::Mode(ToolMode::None) => zipeek_ai_core::ToolChoice::None,
        ToolChoice::Mode(ToolMode::Required) => zipeek_ai_core::ToolChoice::Required,
        ToolChoice::Function { function, .. } => {
            zipeek_ai_core::ToolChoice::Function(function.name)
        }
    };
    let options = GenerationOptions {
        max_output_tokens: raw.max_completion_tokens.or(raw.max_tokens).unwrap_or(512),
        temperature: raw.temperature.unwrap_or(0.2),
        reasoning: match raw.reasoning {
            RealtimeReasoningMode::Auto => ReasoningMode::Auto,
            RealtimeReasoningMode::Disabled => ReasoningMode::Disabled,
            RealtimeReasoningMode::Enabled => ReasoningMode::Enabled,
        },
    };
    let request = GenerationRequest {
        model: raw.model,
        messages,
        options,
        format,
        tools,
        tool_choice,
    };
    request.validate().map_err(|error| error.to_string())?;
    Ok((request, raw.stream))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn accepts_bounded_custom_strict_schema_without_changing_builtin_contracts() {
        let schema = json!({"type":"object","properties":{
            "score":{"type":["integer","null"],"minimum":1,"maximum":10}
        },"required":["score"],"additionalProperties":false});
        let format = |name: &str, schema: Value| {
            json!({"type":"json_schema","json_schema":{
                "name":name,"strict":true,"schema":schema
            }})
        };
        let mut raw = completion("fixture");
        raw.response_format = Some(format("vocabulary_difficulty", schema.clone()));
        let (parsed, _) = validate_request(raw, "fixture").unwrap();
        assert_eq!(schema_for(&parsed.format), Some(schema.clone()));
        assert!(matches!(parsed.format, GenerationFormat::JsonSchema { .. }));
        let mut raw = completion("fixture");
        raw.response_format = Some(format("matching", schema));
        assert!(validate_request(raw, "fixture").is_err());
        let mut raw = completion("fixture");
        raw.response_format = Some(format(
            "custom",
            json!({"type":"object","$ref":"https://example.invalid/schema"}),
        ));
        assert!(validate_request(raw, "fixture").is_err());
    }

    fn completion(model: &str) -> CompletionRequest {
        CompletionRequest {
            model: model.into(),
            messages: vec![RequestMessage {
                role: "user".into(),
                content: Some("你好".into()),
                tool_calls: vec![],
                tool_call_id: None,
            }],
            stream: true,
            temperature: None,
            reasoning: RealtimeReasoningMode::Auto,
            max_tokens: None,
            max_completion_tokens: None,
            response_format: None,
            tools: None,
            tool_choice: None,
        }
    }
    #[test]
    fn http_reasoning_mode_reaches_generation_options() {
        let mut completion = completion("local-gguf");
        completion.reasoning = RealtimeReasoningMode::Disabled;
        let (request, _) = validate_request(completion, "local-gguf").unwrap();
        assert_eq!(request.options.reasoning, ReasoningMode::Disabled);
    }

    #[test]
    fn accepts_only_the_exact_image_scene_schema() {
        let schema = zipeek_ai_protocol::image_scene::json_schema();
        let mut valid = completion("loaded");
        valid.response_format = Some(json!({
            "type": "json_schema",
            "json_schema": {
                "name": "image_scene",
                "strict": true,
                "schema": schema
            }
        }));
        let (parsed, _) = validate_request(valid, "loaded").unwrap();
        assert_eq!(parsed.format, GenerationFormat::ImageScene);

        let mut invalid = completion("loaded");
        invalid.response_format = Some(json!({
            "type": "json_schema",
            "json_schema": {
                "name": "image_scene",
                "strict": true,
                "schema": {"type": "object"}
            }
        }));
        assert!(validate_request(invalid, "loaded").is_err());
    }

    #[test]
    fn translation_schemas_have_distinct_generation_formats() {
        for (name, schema, format) in [
            (
                "sentence_pair",
                json!({
                    "type":"object", "additionalProperties":false,
                    "required":["chinese","english"],
                    "properties":{"chinese":{"type":"string"},"english":{"type":"string"}}
                }),
                GenerationFormat::SentencePair,
            ),
            (
                "translation_evaluation",
                json!({
                    "type":"object", "additionalProperties":false,
                    "required":["accurate","feedback","suggested_translation"],
                    "properties":{"accurate":{"type":"boolean"},"feedback":{"type":"string"},"suggested_translation":{"type":"string"}}
                }),
                GenerationFormat::TranslationEvaluation,
            ),
        ] {
            let mut raw = completion("loaded");
            raw.response_format = Some(json!({"type":"json_schema","json_schema":{
                "name":name,"strict":true,"schema":schema
            }}));
            assert_eq!(validate_request(raw, "loaded").unwrap().0.format, format);
        }
    }

    #[test]
    fn narrative_and_matching_schemas_are_strictly_validated() {
        for (name, format) in [
            ("matching", GenerationFormat::Matching),
            (
                "sentence_transformation",
                GenerationFormat::SentenceTransformation,
            ),
            ("dialogue_response", GenerationFormat::DialogueResponse),
            ("story_builder", GenerationFormat::StoryBuilder),
            ("story_sentences", GenerationFormat::StorySentences),
            (
                "reading_comprehension",
                GenerationFormat::ReadingComprehension,
            ),
            (
                "conversation_practice",
                GenerationFormat::ConversationPractice,
            ),
        ] {
            let schema = schema_for(&format).unwrap();
            let mut request = completion("loaded");
            request.response_format = Some(json!({
                "type":"json_schema", "json_schema": {
                    "name":name, "strict":true, "schema":schema
                }
            }));
            assert_eq!(
                validate_request(request, "loaded").unwrap().0.format,
                format
            );
            let mut extra = completion("loaded");
            extra.response_format = Some(json!({
                "type":"json_schema", "json_schema": {
                    "name":name, "strict":true, "schema": {"type":"object"}
                }
            }));
            assert!(validate_request(extra, "loaded").is_err());
        }
    }

    #[test]
    fn rejects_unsupported_model_roles_and_structured_output() {
        assert!(validate_request(completion("different"), "loaded").is_err());
        let mut request = completion("loaded");
        request.messages[0].role = "tool".into();
        assert!(validate_request(request, "loaded").is_err());
        let mut request = completion("loaded");
        request.response_format = Some(json!({"type":"json_schema"}));
        assert!(validate_request(request, "loaded").is_err());
    }
    #[test]
    fn validates_client_request_defaults() {
        let (request, streaming) = validate_request(completion("loaded"), "loaded").unwrap();
        assert!(streaming);
        assert_eq!(request.options.max_output_tokens, 512);
        assert_eq!(request.messages[0].role, ChatRole::User);
    }
}
