use crate::{validate_schema, validate_value};
use futures_util::future::{
    AbortHandle, AbortRegistration, Abortable, Either, LocalBoxFuture, select,
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    future::Future,
    rc::Rc,
};
use zipeek_ai_client::{AiClient, AiClientError, ToolTurnRequest};
use zipeek_ai_protocol::tool_calling::validate_tools;
use zipeek_ai_protocol::tool_calling::{ToolChoice, ToolDefinition, ToolFinishReason, ToolMessage};

type Handler = Rc<dyn Fn(Value) -> LocalBoxFuture<'static, Result<Value, AiClientError>>>;

#[derive(Default)]
pub struct ToolRegistry {
    tools: BTreeMap<String, (ToolDefinition, Handler)>,
}

impl ToolRegistry {
    pub fn register<F, Fut>(
        &mut self,
        definition: ToolDefinition,
        handler: F,
    ) -> Result<(), AiClientError>
    where
        F: Fn(Value) -> Fut + 'static,
        Fut: Future<Output = Result<Value, AiClientError>> + 'static,
    {
        let name = definition.function.name.clone();
        validate_schema(&definition.function.parameters)
            .map_err(|error| AiClientError(error.to_string()))?;
        if self.tools.contains_key(&name) {
            return Err(AiClientError("Tool handler is already registered".into()));
        }
        let mut definitions = self.definitions();
        definitions.push(definition.clone());
        validate_tools(&definitions, &ToolChoice::default())
            .map_err(|error| AiClientError(error.to_string()))?;
        self.tools.insert(
            name,
            (definition, Rc::new(move |value| Box::pin(handler(value)))),
        );
        Ok(())
    }

    pub fn definitions(&self) -> Vec<ToolDefinition> {
        self.tools
            .values()
            .map(|(definition, _)| definition.clone())
            .collect()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ToolExecutionLimits {
    pub max_rounds: usize,
    pub max_calls: usize,
    pub max_result_bytes: usize,
    pub max_total_bytes: usize,
}

impl Default for ToolExecutionLimits {
    fn default() -> Self {
        Self {
            max_rounds: 4,
            max_calls: 12,
            max_result_bytes: 32 * 1024,
            max_total_bytes: 256 * 1024,
        }
    }
}

pub struct ToolSessionRequest<'a> {
    pub messages: Vec<ToolMessage>,
    pub registry: &'a ToolRegistry,
    pub api_key: &'a str,
    pub limits: ToolExecutionLimits,
}

#[derive(Clone)]
pub struct ToolCancellation(AbortHandle);

pub struct ToolRunRegistration(AbortRegistration);

impl ToolCancellation {
    pub fn new() -> (Self, ToolRunRegistration) {
        let (handle, registration) = AbortHandle::new_pair();
        (Self(handle), ToolRunRegistration(registration))
    }

    pub fn cancel(&self) {
        self.0.abort();
    }
}

pub struct ToolSessionResult<T> {
    pub value: T,
    pub tool_calls: usize,
}

pub async fn run_session<T, F, D>(
    client: &AiClient,
    request: ToolSessionRequest<'_>,
    cancellation: ToolRunRegistration,
    deadline: D,
    validate_final: F,
) -> Result<ToolSessionResult<T>, AiClientError>
where
    F: FnOnce(&str) -> Result<T, AiClientError>,
    D: Future<Output = ()>,
{
    let execution = Abortable::new(execute(client, request, validate_final), cancellation.0);
    match select(Box::pin(execution), Box::pin(deadline)).await {
        Either::Left((result, _)) => {
            result.map_err(|_| AiClientError("AI tool execution cancelled".into()))?
        }
        Either::Right(((), _)) => Err(AiClientError(
            "AI tool execution exceeded its deadline".into(),
        )),
    }
}

async fn execute<T, F>(
    client: &AiClient,
    request: ToolSessionRequest<'_>,
    validate_final: F,
) -> Result<ToolSessionResult<T>, AiClientError>
where
    F: FnOnce(&str) -> Result<T, AiClientError>,
{
    let limits = request.limits;
    if !(1..=16).contains(&limits.max_rounds)
        || !(1..=64).contains(&limits.max_calls)
        || limits.max_result_bytes == 0
        || limits.max_result_bytes > 64 * 1024
        || limits.max_total_bytes == 0
        || limits.max_total_bytes > 256 * 1024
    {
        return Err(AiClientError("AI tool execution limits are invalid".into()));
    }
    let definitions = request.registry.definitions();
    let mut messages = request.messages;
    let mut calls = 0;
    let mut seen_ids: BTreeSet<_> = messages
        .iter()
        .flat_map(|message| message.tool_calls.iter().map(|call| call.id.clone()))
        .collect();
    let mut seen_requests = BTreeSet::new();
    for round in 0..=limits.max_rounds {
        let context_bytes = serde_json::to_vec(&messages)
            .map_err(|_| AiClientError("Cannot encode tool context".into()))?
            .len();
        if context_bytes > limits.max_total_bytes {
            return Err(AiClientError(
                "AI tool execution exceeded its context byte budget".into(),
            ));
        }
        let turn = client
            .complete_tool_turn(
                ToolTurnRequest::new(&messages, &definitions),
                request.api_key,
                |_| {},
            )
            .await?;
        if context_bytes.saturating_add(
            serde_json::to_vec(&turn.message)
                .map_err(|_| AiClientError("Cannot encode assistant tool message".into()))?
                .len(),
        ) > limits.max_total_bytes
        {
            return Err(AiClientError(
                "AI output exceeded the tool-session byte budget".into(),
            ));
        }
        if turn.finish_reason == ToolFinishReason::Stop {
            let content = turn.message.content.as_deref().ok_or_else(|| {
                AiClientError("AI returned no final tool-session response".into())
            })?;
            if content.len() > limits.max_total_bytes {
                return Err(AiClientError(
                    "AI final output exceeded its byte budget".into(),
                ));
            }
            return Ok(ToolSessionResult {
                value: validate_final(content)?,
                tool_calls: calls,
            });
        }
        if round == limits.max_rounds || calls + turn.message.tool_calls.len() > limits.max_calls {
            return Err(AiClientError(
                "AI exceeded tool-round or invocation limit".into(),
            ));
        }
        let mut pending = Vec::new();
        for call in &turn.message.tool_calls {
            let arguments: Value = serde_json::from_str(&call.function.arguments)
                .map_err(|_| AiClientError("Invalid tool arguments".into()))?;
            let signature = (
                call.function.name.clone(),
                canonical_arguments(arguments.clone()).to_string(),
            );
            if !seen_ids.insert(call.id.clone()) || !seen_requests.insert(signature) {
                return Err(AiClientError(
                    "AI repeated a tool-call ID or identical lookup".into(),
                ));
            }
            let handler = request
                .registry
                .tools
                .get(&call.function.name)
                .map(|(_, handler)| handler.clone())
                .ok_or_else(|| AiClientError("AI requested an unregistered tool".into()))?;
            let definition = &request.registry.tools[&call.function.name].0;
            validate_value(&definition.function.parameters, &arguments)
                .map_err(|error| AiClientError(error.to_string()))?;
            pending.push((call.id.clone(), arguments, handler));
        }
        messages.push(turn.message);
        for (id, arguments, handler) in pending {
            let result = handler(arguments).await?;
            let result = serde_json::to_string(&result)
                .map_err(|_| AiClientError("Tool result cannot be encoded".into()))?;
            if result.len() > limits.max_result_bytes {
                return Err(AiClientError("Tool result exceeded its byte budget".into()));
            }
            let result = ToolMessage::result(id, result);
            let size = serde_json::to_vec(&messages)
                .map_err(|_| AiClientError("Cannot encode tool context".into()))?
                .len()
                .saturating_add(
                    serde_json::to_vec(&result)
                        .map_err(|_| AiClientError("Cannot encode tool result".into()))?
                        .len(),
                );
            if size > limits.max_total_bytes {
                return Err(AiClientError(
                    "Tool result exceeded the tool-session context budget".into(),
                ));
            }
            messages.push(result);
            calls += 1;
        }
    }
    Err(AiClientError(
        "AI did not complete within tool-round limit".into(),
    ))
}

fn canonical_arguments(value: Value) -> Value {
    match value {
        Value::Object(properties) => Value::Object(
            properties
                .into_iter()
                .map(|(key, value)| (key, canonical_arguments(value)))
                .collect::<BTreeMap<_, _>>()
                .into_iter()
                .collect(),
        ),
        Value::Array(values) => Value::Array(values.into_iter().map(canonical_arguments).collect()),
        value => value,
    }
}
