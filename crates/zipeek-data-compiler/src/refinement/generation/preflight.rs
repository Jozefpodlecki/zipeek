//! Read-only provider readiness check. No dictionary index, output files or canonical writes.
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use zipeek_ai_client::{
    AiClient, CapabilitySupport, FunctionDefinition, ProviderCapabilities, RealtimeReasoningMode,
    ResponseFormat, StreamUpdate, ToolDefinition, ToolMessage, ToolRole, ToolType,
};
use zipeek_ai_tools::{
    ToolCancellation, ToolExecutor, ToolRegistry, ToolRejection, ToolSessionRequest, validate_value,
};
use zipeek_data_protocol::{EntryKind, ExpressionSubtype};

use super::super::workflow::Stage;
use super::{
    super::proposal::invalid,
    config::ModelConfig,
    lexical::LexicalScope,
    schema::{Decision, LexicalResponse},
};
use crate::error::{CompilerError, Result};

const DEADLINE: Duration = Duration::from_secs(300);
const PROBE: &str = "zpk-tool-probe-71cf";

pub fn refine_check() -> Result<Value> {
    let config = ModelConfig::from_env()?;
    let client = AiClient::new(&config.endpoint, &config.model)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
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
    let mut capabilities = ProviderCapabilities::configured(
        config.context_budget,
        config.tool_options.max_completion_tokens,
    )?;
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
    let executor = ToolExecutor::new(client.with_model(config.model_for(Stage::Research))?);
    let (_, registration) = ToolCancellation::new();
    let started = Instant::now();
    tracing::info!(
        stage = "tool_round_trip",
        "Checking native tool calls and correlated results"
    );
    let outcome = executor.collect_evidence(ToolSessionRequest {
        messages: vec![ToolMessage::text(ToolRole::User,
            "Call readiness_probe exactly once, then stop. No final prose is required; the compiler retains the tool result for a separate structured request.")],
        registry: &registry, api_key: &config.api_key,
        limits: config.tool_limits, options: config.tool_options,
    }, registration, tokio::time::sleep(DEADLINE)).await?;
    if outcome.tool_calls != 1 {
        return Err(invalid(
            "preflight requires exactly one actual tool invocation",
        ));
    }
    let mut evidence = None;
    for message in outcome
        .history
        .iter()
        .filter(|message| message.role == ToolRole::Tool)
    {
        let content = message
            .content
            .as_deref()
            .ok_or_else(|| invalid("preflight did not retain the correlated tool result"))?;
        let result: Value = serde_json::from_str(content).map_err(|error| {
            invalid(format!("preflight tool result is not valid JSON: {error}"))
        })?;
        if !ToolRejection::is_result(&result) {
            evidence = Some(result);
        }
    }
    let evidence =
        evidence.ok_or_else(|| invalid("preflight did not retain successful tool evidence"))?;
    if evidence["probe"].as_str() != Some(PROBE) {
        return Err(invalid(
            "preflight tool result did not contain its expected marker",
        ));
    }
    tracing::info!(stage = "tool_round_trip", tool_calls = outcome.tool_calls, rejected_calls = outcome.rejected_calls,
        termination = ?outcome.termination,
        elapsed_ms = started.elapsed().as_millis() as u64, "Tool round trip passed");

    let started = Instant::now();
    tracing::info!(
        stage = "custom_schema",
        "Checking application-owned strict JSON schema"
    );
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
    let options = config.completion_options(Stage::Lexical);
    let usage = config.context_budget.measure(
        &(&messages, &format),
        options.max_completion_tokens.unwrap_or(512),
    )?;
    if !usage.fits() {
        return Err(invalid(
            "preflight structured request exceeds configured context budget",
        ));
    }
    let text = tokio::time::timeout(
        DEADLINE,
        client.complete_with_options(messages, &config.api_key, Some(&format), options, |_| {}),
    )
    .await
    .map_err(|_| CompilerError::StructuredDeadline {
        stage: Stage::Preflight,
    })??;
    let value: Value = serde_json::from_str(&text).map_err(CompilerError::StructuredJson)?;
    validate_value(&schema, &value).map_err(CompilerError::EvidenceContract)?;
    if value["value"].as_str() != Some(PROBE) {
        return Err(invalid(
            "preflight structured output did not preserve the retrieved tool marker",
        ));
    }
    if value["eligible_reference_ids"] != json!([17])
        || value["unsupported_reference_ids"] != json!([])
    {
        return Err(invalid(
            "preflight structured output did not preserve the scoped-reference constraints",
        ));
    }
    tracing::info!(
        stage = "custom_schema",
        elapsed_ms = started.elapsed().as_millis() as u64,
        "Custom schema, scoped references and evidence handoff passed"
    );
    check_lexical_contract(client, config).await?;
    capabilities.native_tools = CapabilitySupport::Observed;
    capabilities.strict_structured_output = CapabilitySupport::Observed;
    Ok(json!({"status":"passed","tool_round_trip":true,
        "research_termination":format!("{:?}", outcome.termination),
        "custom_schema":true,"scoped_reference_schema":true,"evidence_handoff":true,
        "lexical_response_schema":true,"lexical_word_probe":true,"lexical_expression_probe":true,
        "configured_context_tokens":config.context_budget.window_tokens,"capabilities":capabilities,
        "context_reserve_tokens":config.context_budget.reserve_tokens,
        "token_counting":"estimated","tool_calls":outcome.tool_calls,"rejected_calls":outcome.rejected_calls,"canonical_written":false}))
}

async fn check_lexical_contract(client: &AiClient, config: &ModelConfig) -> Result<()> {
    let scope = LexicalScope::readiness_probe();
    let schema = scope.response_schema();
    let format = ResponseFormat::strict_schema(Stage::Lexical.schema_name(), schema.clone());
    let mut options = config.completion_options(Stage::Lexical);
    options.max_completion_tokens = Some(options.max_completion_tokens.unwrap_or(2048).min(2048));
    for (headword, gloss, classification, kind, subtype, selectors) in [
        (
            "学习",
            "to study; to learn",
            "word",
            EntryKind::Word,
            None,
            vec![1],
        ),
        (
            "画蛇添足",
            "to ruin something by adding unnecessary details",
            "idiom:chengyu",
            EntryKind::Idiom,
            Some(ExpressionSubtype::Chengyu),
            vec![],
        ),
    ] {
        let messages = vec![ToolMessage::text(ToolRole::User, json!({
            "headword":headword,
            "source_gloss":gloss,
            "compiler_owned_reference_scope":scope.prompt_data(),
            "task":"This is a synthetic lexical contract readiness test, not a dictionary proposal. Return one proposal with one valid sense based on source_gloss. Use the exact supplied classification and related_source_indices. All category and grammar arrays must be empty. Complete every required field. Return only JSON.",
            "classification":classification,
            "related_source_indices":selectors
        }).to_string())];
        let usage = config.context_budget.measure(
            &(&messages, &format),
            options.max_completion_tokens.unwrap_or(2048),
        )?;
        if !usage.fits() {
            return Err(invalid(
                "preflight lexical request exceeds configured context budget",
            ));
        }
        let started = Instant::now();
        let mut reasoning_chars = 0;
        let result = tokio::time::timeout(
            DEADLINE,
            client.complete_with_options(
                messages,
                &config.api_key,
                Some(&format),
                options,
                |update| {
                    if let StreamUpdate::Reasoning { received_chars } = update {
                        reasoning_chars = reasoning_chars.max(received_chars);
                    }
                },
            ),
        )
        .await
        .map_err(|_| CompilerError::StructuredDeadline {
            stage: Stage::Preflight,
        })?;
        if options.reasoning == Some(RealtimeReasoningMode::Disabled) && reasoning_chars > 0 {
            return Err(invalid(format!(
                "provider returned {reasoning_chars} reasoning characters despite disabled reasoning in lexical preflight; disable thinking in the loaded model"
            )));
        }
        let text = result?;
        let value: Value = serde_json::from_str(&text).map_err(CompilerError::StructuredJson)?;
        validate_value(&schema, &value).map_err(CompilerError::EvidenceContract)?;
        let response: LexicalResponse =
            serde_json::from_value(value).map_err(CompilerError::StructuredDecode)?;
        let draft = scope.draft_from_response(&response)?;
        scope.validate(&draft)?;
        let source_pairs = draft
            .related_sources
            .iter()
            .map(|source| (source.snapshot_id, source.record_id))
            .collect::<Vec<_>>();
        let expected_sources = if selectors.is_empty() {
            vec![]
        } else {
            vec![(2, 7)]
        };
        if draft.decision != Decision::Propose
            || draft.kind != Some(kind)
            || draft.expression_subtype != subtype
            || draft.senses.len() != 1
            || source_pairs != expected_sources
        {
            return Err(invalid(format!(
                "preflight lexical classification or source selection failed for {headword}"
            )));
        }
        tracing::info!(
            headword,
            classification,
            reasoning_chars,
            elapsed_ms = started.elapsed().as_millis() as u64,
            "Lexical response contract probe passed"
        );
    }
    Ok(())
}
