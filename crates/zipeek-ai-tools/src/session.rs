use crate::context;
use crate::*;
use futures_util::future::{
    AbortHandle, AbortRegistration, Abortable, Either, LocalBoxFuture, select,
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    future::Future,
    rc::Rc,
};
use tracing::Instrument;
use zipeek_ai_client::ContextBudget;
use zipeek_ai_client::StreamUpdate;
use zipeek_ai_client::ResponseFormat;
use zipeek_ai_client::ToolRole;
use zipeek_ai_client::*;
use zipeek_ai_protocol::tool_calling::validate_tools;

type Handler = Rc<dyn Fn(Value) -> LocalBoxFuture<'static, Result<ToolOutcome, AiClientError>>>;

pub enum ToolSessionEvent {
    Request { turn: usize, payload: Value },
    Update(StreamUpdate),
    Response { turn: usize, payload: Value },
}

pub type ToolSessionObserver = Rc<dyn Fn(ToolSessionEvent)>;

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
        self.register_with_rejections(definition, move |value| {
            let future = handler(value);
            async move { future.await.map(ToolOutcome::Success) }
        })
    }

    pub fn register_with_rejections<F, Fut>(
        &mut self,
        definition: ToolDefinition,
        handler: F,
    ) -> Result<(), AiClientError>
    where
        F: Fn(Value) -> Fut + 'static,
        Fut: Future<Output = Result<ToolOutcome, AiClientError>> + 'static,
    {
        let name = definition.function.name.clone();
        validate_schema(&definition.function.parameters).map_err(AiClientError::Contract)?;
        if self.tools.contains_key(&name) {
            return Err(AiClientError::Message(
                "Tool handler is already registered".into(),
            ));
        }
        let mut definitions = self.definitions();
        definitions.push(definition.clone());
        validate_tools(&definitions, &ToolChoice::default()).map_err(AiClientError::Contract)?;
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

#[derive(Clone, Debug)]
pub struct ToolSessionOptions {
    pub final_response_format: Option<ResponseFormat>,
    pub final_reasoning: Option<RealtimeReasoningMode>,
    pub streaming: bool,
    pub max_completion_tokens: Option<u32>,
    pub reasoning: Option<RealtimeReasoningMode>,
    pub require_initial_tool: bool,
    pub retry_empty_turn: bool,
    pub context_budget: Option<ContextBudget>,
}

impl ToolSessionOptions {
    pub fn reserved_output_tokens(&self) -> u32 {
        self.max_completion_tokens.unwrap_or(2048)
    }
}

impl Default for ToolSessionOptions {
    fn default() -> Self {
        Self {
            final_response_format: None,
            final_reasoning: None,
            streaming: true,
            max_completion_tokens: Some(2048),
            reasoning: None,
            require_initial_tool: false,
            retry_empty_turn: false,
            context_budget: None,
        }
    }
}

pub struct ToolSessionRequest<'a> {
    pub messages: Vec<ToolMessage>,
    pub registry: &'a ToolRegistry,
    pub api_key: &'a str,
    pub limits: ToolExecutionLimits,
    pub options: ToolSessionOptions,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolSessionTermination {
    FinalText,
    EmptyStopAfterTools,
    NoSupplementaryEvidence,
    EvidenceBudgetReached,
}

pub struct ToolSessionResult<T> {
    pub value: T,
    pub inference_requests: usize,
    pub tool_calls: usize,
    pub rejected_calls: usize,
    pub history: Vec<ToolMessage>,
    pub termination: ToolSessionTermination,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CompletionPolicy {
    FinalText,
    Evidence,
    SupplementaryEvidence,
}

pub(super) async fn run_session<T, F, D>(
    client: &AiClient,
    request: ToolSessionRequest<'_>,
    cancellation: ToolRunRegistration,
    deadline: D,
    policy: CompletionPolicy,
    validate_final: F,
    observer: Option<ToolSessionObserver>,
) -> Result<ToolSessionResult<T>, AiClientError>
where
    F: FnOnce(&str) -> Result<T, AiClientError>,
    D: Future<Output = ()>,
{
    let execution = Abortable::new(
        execute(client, request, policy, validate_final, observer),
        cancellation.0,
    );
    match select(Box::pin(execution), Box::pin(deadline)).await {
        Either::Left((result, _)) => result.map_err(|_| AiClientError::Cancelled)?,
        Either::Right(((), _)) => Err(AiClientError::Deadline),
    }
}

async fn execute<T, F>(
    client: &AiClient,
    request: ToolSessionRequest<'_>,
    policy: CompletionPolicy,
    validate_final: F,
    observer: Option<ToolSessionObserver>,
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
        return Err(AiClientError::Message(
            "AI tool execution limits are invalid".into(),
        ));
    }
    let definitions = request.registry.definitions();
    let definition_bytes = serde_json::to_vec(&definitions)
        .map_err(|_| AiClientError::Message("Cannot encode tool definitions".into()))?
        .len();
    let options = request.options;
    let mut empty_retry_available = options.retry_empty_turn;
    tracing::info!(tool_count = definitions.len(), definition_bytes,
        max_rounds = limits.max_rounds, max_calls = limits.max_calls,
        max_result_bytes = limits.max_result_bytes, max_context_bytes = limits.max_total_bytes,
        output_tokens = ?options.max_completion_tokens, completion_policy = ?policy,
        "Starting tool session");
    let mut messages = request.messages;
    let initial_len = messages.len();
    let compact = policy != CompletionPolicy::FinalText && options.context_budget.is_some();
    let mut inference_requests = 0;
    let mut calls = 0;
    let mut rejected = 0;
    let mut seen_ids: BTreeSet<_> = messages
        .iter()
        .flat_map(|message| message.tool_calls.iter().map(|call| call.id.clone()))
        .collect();
    let mut seen_requests = BTreeSet::new();
    let mut force_final = false;
    for round in 0..=limits.max_rounds {
        if compact
            && calls > 0
            && (round >= limits.max_rounds || calls + rejected >= limits.max_calls)
        {
            tracing::info!(
                tool_calls = calls,
                rejected_calls = rejected,
                "Evidence collection reached its configured invocation budget"
            );
            return Ok(ToolSessionResult {
                inference_requests,
                value: validate_final("")?,
                tool_calls: calls,
                rejected_calls: rejected,
                history: messages,
                termination: ToolSessionTermination::EvidenceBudgetReached,
            });
        }
        let finalizing = policy == CompletionPolicy::FinalText
            && (force_final || round >= limits.max_rounds || calls + rejected >= limits.max_calls);
        if finalizing {
            messages.push(ToolMessage::text(ToolRole::User,
                "The supplementary tool budget is closed. Do not request additional tools. Return the requested final answer using the available evidence and the original output contract."));
            tracing::info!(
                round = round + 1,
                tool_calls = calls,
                rejected_calls = rejected,
                "Requesting final answer without tool calls"
            );
        }
        let working = context::prepare(
            &messages,
            initial_len,
            &definitions,
            limits.max_total_bytes,
            options.context_budget,
            options.reserved_output_tokens(),
            compact,
        )?;
        let Some(mut working) = working else {
            if compact && (calls > 0 || policy == CompletionPolicy::SupplementaryEvidence) {
                tracing::info!(
                    tool_calls = calls,
                    "Evidence context budget reached; retaining completed lookups"
                );
                return Ok(ToolSessionResult {
                    inference_requests,
                    value: validate_final("")?,
                    tool_calls: calls,
                    rejected_calls: rejected,
                    history: messages,
                    termination: ToolSessionTermination::EvidenceBudgetReached,
                });
            }
            return Err(AiClientError::ContextBudget);
        };
        let context_bytes = working.bytes;
        tracing::info!(round = round + 1, calls_so_far = calls, rejected_calls = rejected,
            context_bytes, definition_bytes, estimated_input_tokens = ?working.estimated_tokens,
            input_token_limit = ?working.input_limit, compacted_rounds = working.omitted_rounds,
            compacted_assistant_prose = working.omitted_assistant_prose,
            "Requesting tool round");
        let turn = loop {
            let mut turn_request = ToolTurnRequest::new(&working.messages, &definitions);
            turn_request.streaming = options.streaming;
            turn_request.max_completion_tokens = options.max_completion_tokens;
            turn_request.reasoning = options.reasoning;
            if finalizing {
                turn_request.tool_choice = ToolChoice::Mode(ToolMode::None);
                if let Some(format) = &options.final_response_format {
                    turn_request.tools = &[];
                    turn_request.response_format = Some(format);
                    turn_request.reasoning = options.final_reasoning.or(options.reasoning);
                }
            } else if options.require_initial_tool && round == 0 {
                turn_request.tool_choice = ToolChoice::Mode(ToolMode::Required);
            }
            if let Some(format) = turn_request.response_format {
                let input = (&working.messages, format);
                if serde_json::to_vec(&input).map_err(AiClientError::Json)?.len() > limits.max_total_bytes {
                    return Err(AiClientError::ContextBudget);
                }
                if let Some(budget) = options.context_budget
                    && !budget.measure(&input, options.reserved_output_tokens())?.fits() {
                    return Err(AiClientError::ContextBudget);
                }
            }
            inference_requests += 1;
            if let Some(observer) = &observer {
                observer(ToolSessionEvent::Request {
                    turn: inference_requests,
                    payload: serde_json::json!({
                        "messages": turn_request.messages, "tools": turn_request.tools,
                        "tool_choice": turn_request.tool_choice, "stream": turn_request.streaming,
                        "temperature": turn_request.temperature, "max_completion_tokens": turn_request.max_completion_tokens,
                    "reasoning": turn_request.reasoning, "response_format": turn_request.response_format
                    }),
                });
            }
            let result = client
                .complete_tool_turn_outcome(turn_request, request.api_key, |update| {
                    if let Some(observer) = &observer {
                        observer(ToolSessionEvent::Update(update));
                    }
                })
                .instrument(tracing::info_span!("tool_round", round = round + 1))
                .await;
            if let (Some(observer), Err(error)) = (&observer, &result) {
                observer(ToolSessionEvent::Response {
                    turn: inference_requests,
                    payload: serde_json::json!({"error_class": error.class()}),
                });
            }
            let result = match result {
                Ok(ToolTurnOutcome::EmptyStop)
                    if policy != CompletionPolicy::FinalText && calls > 0 =>
                {
                    tracing::info!(rounds = round + 1, tool_calls = calls, rejected_calls = rejected,
                        termination = ?ToolSessionTermination::EmptyStopAfterTools,
                        "Evidence collection completed without a prose conclusion; retaining correlated tool results");
                    return Ok(ToolSessionResult {
                        inference_requests,
                        value: validate_final("")?,
                        tool_calls: calls,
                        rejected_calls: rejected,
                        history: messages,
                        termination: ToolSessionTermination::EmptyStopAfterTools,
                    });
                }
                Ok(ToolTurnOutcome::EmptyStop)
                    if policy == CompletionPolicy::SupplementaryEvidence
                        && calls == 0
                        && rejected == 0 =>
                {
                    tracing::warn!(rounds = round + 1, termination = ?ToolSessionTermination::NoSupplementaryEvidence,
                        "Provider stopped before supplementary lookup; proceeding with application-owned evidence only");
                    return Ok(ToolSessionResult {
                        inference_requests,
                        value: validate_final("")?,
                        tool_calls: calls,
                        rejected_calls: rejected,
                        history: messages,
                        termination: ToolSessionTermination::NoSupplementaryEvidence,
                    });
                }
                Ok(outcome) => outcome.into_turn(),
                Err(error) => Err(error),
            };
            match result {
                Ok(turn) => {
                    if let Some(observer) = &observer {
                        observer(ToolSessionEvent::Response {
                            turn: inference_requests,
                            payload: serde_json::json!({"message": turn.message, "finish_reason": turn.finish_reason}),
                        });
                    }
                    break turn;
                }
                Err(error) if empty_retry_available && error.is_empty_tool_completion() => {
                    empty_retry_available = false;
                    working.messages.push(ToolMessage::text(ToolRole::User,
                        if finalizing {
                            "The previous completion was empty. Provide the requested final answer as assistant content. No further tool calls are allowed."
                        } else {
                            "The previous completion was empty. Invoke a registered tool with valid arguments now, or provide the requested final answer as assistant content. Reasoning alone cannot complete this request."
                        }));
                    if serde_json::to_vec(&(&working.messages, &definitions))
                        .map_err(AiClientError::Json)?
                        .len()
                        > limits.max_total_bytes
                    {
                        return Err(AiClientError::ContextBudget);
                    }
                    if let Some(budget) = options.context_budget
                        && !budget
                            .measure(
                                &(&working.messages, &definitions),
                                options.reserved_output_tokens(),
                            )?
                            .fits()
                    {
                        return Err(AiClientError::ContextBudget);
                    }
                    tracing::warn!(
                        round = round + 1,
                        "Correcting one empty tool completion; no handler executed for failed turn"
                    );
                }
                Err(error)
                    if policy == CompletionPolicy::SupplementaryEvidence
                        && matches!(
                            error.class(),
                            AiFailureClass::OutputLimit
                                | AiFailureClass::ContextBudget
                                | AiFailureClass::EmptyCompletion
                        ) =>
                {
                    tracing::warn!(round = round + 1, tool_calls = calls, rejected_calls = rejected,
                        error = %error, "Supplementary research exhausted; retaining completed evidence");
                    return Ok(ToolSessionResult {
                        inference_requests,
                        value: validate_final("")?,
                        tool_calls: calls,
                        rejected_calls: rejected,
                        history: messages,
                        termination: ToolSessionTermination::EvidenceBudgetReached,
                    });
                }
                Err(source) => {
                    return Err(AiClientError::ToolRound {
                        round: round + 1,
                        source: Box::new(source),
                    });
                }
            }
        };
        tracing::info!(round = round + 1, finish_reason = ?turn.finish_reason,
            tool_calls = turn.message.tool_calls.len(),
            content_bytes = turn.message.content.as_ref().map_or(0, String::len),
            "Tool round completed");
        if !compact
            && context_bytes.saturating_add(
                serde_json::to_vec(&turn.message)
                    .map_err(|_| {
                        AiClientError::Message("Cannot encode assistant tool message".into())
                    })?
                    .len(),
            ) > limits.max_total_bytes
        {
            return Err(AiClientError::Message(
                "AI output exceeded the tool-session byte budget".into(),
            ));
        }
        if turn.finish_reason == ToolFinishReason::Stop {
            if policy == CompletionPolicy::SupplementaryEvidence && calls == 0 && rejected == 0 {
                tracing::warn!(rounds = round + 1, termination = ?ToolSessionTermination::NoSupplementaryEvidence,
                    "Provider concluded without supplementary lookup; ignoring unverified prose");
                return Ok(ToolSessionResult {
                    inference_requests,
                    value: validate_final("")?,
                    tool_calls: calls,
                    rejected_calls: rejected,
                    history: messages,
                    termination: ToolSessionTermination::NoSupplementaryEvidence,
                });
            }
            if policy != CompletionPolicy::FinalText && calls == 0 {
                return Err(AiClientError::Message(
                    "Evidence collection requires at least one completed tool invocation".into(),
                ));
            }
            let content = turn.message.content.as_deref().ok_or_else(|| {
                AiClientError::Message("AI returned no final tool-session response".into())
            })?;
            if content.len() > limits.max_total_bytes {
                return Err(AiClientError::Message(
                    "AI final output exceeded its byte budget".into(),
                ));
            }
            if policy == CompletionPolicy::FinalText && !finalizing && options.final_response_format.is_some()
                && serde_json::from_str::<Value>(content).is_err() && round < limits.max_rounds {
                force_final = true;
                tracing::warn!("Malformed final JSON; requesting one constrained final answer");
                continue;
            }
            let value = validate_final(content)?;
            tracing::info!(rounds = round + 1, tool_calls = calls, rejected_calls = rejected,
                termination = ?ToolSessionTermination::FinalText, "Tool session finished");
            messages.push(turn.message);
            return Ok(ToolSessionResult {
                inference_requests,
                value,
                tool_calls: calls,
                rejected_calls: rejected,
                history: messages,
                termination: ToolSessionTermination::FinalText,
            });
        }
        if round == limits.max_rounds
            || calls + rejected + turn.message.tool_calls.len() > limits.max_calls
        {
            if compact && calls > 0 {
                tracing::info!(
                    tool_calls = calls,
                    "Evidence invocation budget reached; retaining completed lookups"
                );
                return Ok(ToolSessionResult {
                    inference_requests,
                    value: validate_final("")?,
                    tool_calls: calls,
                    rejected_calls: rejected,
                    history: messages,
                    termination: ToolSessionTermination::EvidenceBudgetReached,
                });
            }
            if policy == CompletionPolicy::FinalText
                && !finalizing
                && round < limits.max_rounds
                && (!options.require_initial_tool || calls > 0)
            {
                tracing::warn!(
                    round = round + 1,
                    requested_calls = turn.message.tool_calls.len(),
                    remaining_calls = limits.max_calls.saturating_sub(calls + rejected),
                    "Discarding over-budget tool batch and requesting final answer"
                );
                force_final = true;
                continue;
            }
            return Err(AiClientError::Message(
                "AI exceeded tool-round or invocation limit".into(),
            ));
        }
        let mut pending = Vec::new();
        for call in &turn.message.tool_calls {
            let arguments: Value = serde_json::from_str(&call.function.arguments)
                .map_err(|_| AiClientError::Message("Invalid tool arguments".into()))?;
            let signature = (
                call.function.name.clone(),
                canonical_arguments(arguments.clone()).to_string(),
            );
            if !seen_ids.insert(call.id.clone()) {
                return Err(AiClientError::Message("AI repeated a tool-call ID".into()));
            }
            let (definition, handler) = request
                .registry
                .tools
                .get(&call.function.name)
                .ok_or_else(|| {
                    AiClientError::Message("AI requested an unregistered tool".into())
                })?;
            let dispatch = if !seen_requests.insert(signature) {
                Err(ToolRejection::RepeatedLookup)
            } else {
                validate_value(&definition.function.parameters, &arguments)
                    .map(|()| handler.clone())
                    .map_err(|error| ToolRejection::InvalidArguments(error.to_string()))
            };

            if policy == CompletionPolicy::FinalText
                && let Err(error) = &dispatch
            {
                if matches!(error, ToolRejection::RepeatedLookup) {
                    force_final = true;
                } else {
                    return Err(AiClientError::Message(format!(
                        "tool {}: {}",
                        call.function.name,
                        error.message()
                    )));
                }
            }
            pending.push((
                call.id.clone(),
                call.function.name.clone(),
                arguments,
                dispatch,
            ));
        }
        messages.push(turn.message);
        for (id, name, arguments, dispatch) in pending {
            let signature = (name.clone(), canonical_arguments(arguments.clone()).to_string());
            let outcome = match dispatch {
                Ok(handler) => {
                    tracing::info!(tool = %name, argument_bytes = arguments.to_string().len(), "Executing tool");
                    handler(arguments)
                        .await
                        .map_err(|source| AiClientError::ToolHandler {
                            name: name.clone(),
                            source: Box::new(source),
                        })?
                }
                Err(error) => ToolOutcome::Rejected(error),
            };
            let unavailable = matches!(outcome, ToolOutcome::Unavailable(_));
            let outcome = match outcome {
                ToolOutcome::Success(value) | ToolOutcome::Unavailable(value) => {
                    if ToolRejection::is_result(&value) {
                        return Err(AiClientError::Message(format!(
                            "tool {name} used reserved tool_error property in a successful result"
                        )));
                    }
                    let size = value.to_string().len();
                    if size > limits.max_result_bytes {
                        ToolOutcome::Rejected(ToolRejection::ResultTooLarge {
                            actual: size,
                            limit: limits.max_result_bytes,
                        })
                    } else if unavailable {
                        ToolOutcome::Unavailable(value)
                    } else {
                        ToolOutcome::Success(value)
                    }
                }
                outcome => outcome,
            };
            let (value, success) = match outcome {
                ToolOutcome::Success(value) => (value, true),
                ToolOutcome::Unavailable(value) => {
                    seen_requests.remove(&signature);
                    (value, false)
                }
                ToolOutcome::Rejected(error) => {
                    if policy == CompletionPolicy::FinalText && !matches!(error, ToolRejection::RepeatedLookup) {
                        return Err(AiClientError::Message(format!(
                            "tool {name}: {}",
                            error.message()
                        )));
                    }
                    tracing::warn!(tool = %name, code = error.code(),
                        detail = %error.message(), "Tool request rejected; returning correlated correction");
                    (error.to_result(), false)
                }
            };
            let result = serde_json::to_string(&value)
                .map_err(|_| AiClientError::Message("Tool result cannot be encoded".into()))?;
            if result.len() > limits.max_result_bytes {
                return Err(AiClientError::Message(format!(
                    "tool {name} result or correction exceeds byte budget"
                )));
            }
            tracing::info!(tool = %name, result_bytes = result.len(), success, "Tool returned");
            let result = ToolMessage::result(id, result);
            let size = serde_json::to_vec(&messages)
                .map_err(|_| AiClientError::Message("Cannot encode tool context".into()))?
                .len()
                .saturating_add(
                    serde_json::to_vec(&result)
                        .map_err(|_| AiClientError::Message("Cannot encode tool result".into()))?
                        .len(),
                );
            if (!compact && size.saturating_add(definition_bytes) > limits.max_total_bytes)
                || size > 256 * 1024
            {
                return Err(AiClientError::Message(format!(
                    "tool {name} exceeded context byte budget: history={size}, tools={definition_bytes}, limit={}",
                    limits.max_total_bytes
                )));
            }
            messages.push(result);
            if success {
                calls += 1;
            } else {
                rejected += 1;
            }
        }
    }
    Err(AiClientError::Message(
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
