//! Read-only provider readiness check. No dictionary index, output files or canonical writes.
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use zipeek_ai_client::{AiClient, FunctionDefinition, ResponseFormat,
    CapabilitySupport, ProviderCapabilities, ToolDefinition, ToolMessage, ToolRole, ToolType};
use zipeek_ai_tools::{ToolCancellation, ToolExecutor, ToolRegistry, ToolSessionRequest,
    ToolRejection, validate_value};

use crate::error::{CompilerError, Result};
use super::{config::ModelConfig, super::proposal::invalid};
use super::super::workflow::Stage;

const DEADLINE: Duration = Duration::from_secs(300);
const PROBE: &str = "zpk-tool-probe-71cf";

pub fn refine_check() -> Result<Value> {
    let config = ModelConfig::from_env()?;
    let client = AiClient::new(&config.endpoint, &config.model)?;
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()
        .map_err(|source| CompilerError::RefinementRuntime { source })?;
    runtime.block_on(async {
        tokio::select! {
            result = check(&client, &config) => result,
            signal = tokio::signal::ctrl_c() => {
                signal.map_err(|source| CompilerError::RefinementRuntime { source })?;
                Err(CompilerError::RefinementCancelled)
            },
        }
    })
}

async fn check(client: &AiClient, config: &ModelConfig) -> Result<Value> {
    let mut capabilities = ProviderCapabilities::configured(config.context_budget, config.tool_options.max_completion_tokens)?;
    tracing::info!(model = %config.model, endpoint_sha256 = %config.endpoint_digest(),
        streaming = config.tool_options.streaming, reasoning = ?config.tool_options.reasoning,
        context_window_tokens = config.context_budget.window_tokens,
        context_reserve_tokens = config.context_budget.reserve_tokens,
        "Starting read-only provider preflight");
    let mut registry = ToolRegistry::default();
    registry.register(ToolDefinition {
        kind: ToolType::Function,
        function: FunctionDefinition {
            name: "readiness_probe".into(),
            description: "Return a synthetic readiness marker. Read-only, no arguments.".into(),
            parameters: json!({"type":"object","properties":{},"required":[],"additionalProperties":false}),
            strict: Some(true),
        },
    }, |_| async { Ok(json!({"probe":PROBE})) })?;
    let executor = ToolExecutor::new(client.clone());
    let (_, registration) = ToolCancellation::new();
    let started = Instant::now();
    tracing::info!(stage = "tool_round_trip", "Checking native tool calls and correlated results");
    let outcome = executor.collect_evidence(ToolSessionRequest {
        messages: vec![ToolMessage::text(ToolRole::User,
            "Call readiness_probe exactly once, then stop. No final prose is required; the compiler retains the tool result for a separate structured request.")],
        registry: &registry, api_key: &config.api_key,
        limits: config.tool_limits, options: config.tool_options,
    }, registration, tokio::time::sleep(DEADLINE)).await?;
    if outcome.tool_calls != 1 {
        return Err(invalid("preflight requires exactly one actual tool invocation"));
    }
    let mut evidence = None;
    for message in outcome.history.iter().filter(|message| message.role == ToolRole::Tool) {
        let content = message.content.as_deref()
            .ok_or_else(|| invalid("preflight did not retain the correlated tool result"))?;
        let result: Value = serde_json::from_str(content)
            .map_err(|error| invalid(format!("preflight tool result is not valid JSON: {error}")))?;
        if !ToolRejection::is_result(&result) {
            evidence = Some(result);
        }
    }
    let evidence = evidence.ok_or_else(|| invalid("preflight did not retain successful tool evidence"))?;
    if evidence["probe"].as_str() != Some(PROBE) {
        return Err(invalid("preflight tool result did not contain its expected marker"));
    }
    tracing::info!(stage = "tool_round_trip", tool_calls = outcome.tool_calls, rejected_calls = outcome.rejected_calls,
        termination = ?outcome.termination,
        elapsed_ms = started.elapsed().as_millis() as u64, "Tool round trip passed");

    let started = Instant::now();
    tracing::info!(stage = "custom_schema", "Checking application-owned strict JSON schema");
    let schema = json!({"type":"object","properties":{
        "value":{"type":"string","minLength":1,"maxLength":128},
        "eligible_reference_ids":{"type":"array","items":{"type":"integer","enum":[17]},"minItems":1,"maxItems":1},
        "unsupported_reference_ids":{"type":"array","items":{"type":"integer"},"minItems":0,"maxItems":0}
    },"required":["value","eligible_reference_ids","unsupported_reference_ids"],"additionalProperties":false});
    let format = ResponseFormat::strict_schema("refinement_readiness_probe", schema.clone());
    let messages = vec![ToolMessage::text(ToolRole::User, json!({
        "evidence": evidence,
        "task": "Return a JSON object whose value is exactly the probe string in evidence, eligible_reference_ids is [17], and unsupported_reference_ids is []. The reference identity is synthetic, for checking schema compatibility only."
    }).to_string())];
    let options = config.completion_options(512);
    let usage = config.context_budget.measure(&(&messages, &format), options.max_completion_tokens.unwrap_or(512))?;
    if !usage.fits() {
        return Err(invalid("preflight structured request exceeds configured context budget"));
    }
    let text = tokio::time::timeout(DEADLINE, client.complete_with_options(
        messages, &config.api_key, Some(&format), options, |_| {},
    )).await.map_err(|_| CompilerError::StructuredDeadline { stage: Stage::Preflight })??;
    let value: Value = serde_json::from_str(&text)
        .map_err(CompilerError::StructuredJson)?;
    validate_value(&schema, &value)
        .map_err(CompilerError::EvidenceContract)?;
    if value["value"].as_str() != Some(PROBE) {
        return Err(invalid("preflight structured output did not preserve the retrieved tool marker"));
    }
    if value["eligible_reference_ids"] != json!([17]) || value["unsupported_reference_ids"] != json!([]) {
        return Err(invalid("preflight structured output did not preserve the scoped-reference constraints"));
    }
    tracing::info!(stage = "custom_schema", elapsed_ms = started.elapsed().as_millis() as u64,
        "Custom schema, scoped references and evidence handoff passed");
    capabilities.native_tools = CapabilitySupport::Observed;
    capabilities.strict_structured_output = CapabilitySupport::Observed;
    Ok(json!({"status":"passed","tool_round_trip":true,
        "research_termination":format!("{:?}", outcome.termination),
        "custom_schema":true,"scoped_reference_schema":true,"evidence_handoff":true,
        "configured_context_tokens":config.context_budget.window_tokens,"capabilities":capabilities,
        "context_reserve_tokens":config.context_budget.reserve_tokens,
        "token_counting":"estimated","tool_calls":outcome.tool_calls,"rejected_calls":outcome.rejected_calls,"canonical_written":false}))
}
