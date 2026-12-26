use super::super::{NativeRefinement, RunOptions, observer::InferenceObserver, state::now_ms};
use super::Settlement;
use serde_json::{Value, json};
use std::time::Duration;
use zipeek_ai_client::*;
use zipeek_ai_protocol::{prompts::difficulty_assessment, structured_schema::difficulty_metrics};
use zipeek_ai_tools::*;
use zipeek_db::refinement::*;

pub enum Proposal {
    Assess {
        drafts: DifficultyMetricDrafts,
        input_sha256: String,
        attribution: Attribution,
    },
    Unchanged,
    Protected,
    Stale,
    RepositoryFailure(RefinementError),
}

fn invalid_response(message: impl ToString) -> AiClientError {
    AiClientError::Provider(AiFailure::new(
        AiFailureClass::InvalidResponse,
        message.to_string(),
    ))
}

pub async fn research(
    worker: &NativeRefinement,
    client: &AiClient,
    config: &WorkerConfig,
    claim: &Claim,
    options: &RunOptions,
) -> Result<Proposal, AiClientError> {
    worker.event(
        "loading_difficulty",
        "Loading vocabulary difficulty context",
    );
    let research = match worker.0.database.difficulty_research(claim).await {
        Ok(value) => value,
        Err(RefinementError::Conflict) => return Ok(Proposal::Stale),
        Err(RefinementError::Protected) => return Ok(Proposal::Protected),
        Err(error) => return Ok(Proposal::RepositoryFailure(error)),
    };
    let context = &research.context;
    worker.control().status.headword = Some(context.input.simplified.clone());
    if let Some(existing) = &research.existing {
        if existing.input_current {
            return Ok(Proposal::Unchanged);
        }
        if existing.reviewed() {
            return Ok(Proposal::Protected);
        }
    }
    let methodology = &context.methodology;
    let metrics = methodology
        .definition
        .metrics
        .iter()
        .filter(|metric| metric.assessment_method == AssessmentMethod::EditorialOrAi)
        .collect::<Vec<_>>();
    let schema = difficulty_metrics(metrics.iter().map(|metric| metric.id.as_str()));
    validate_schema(&schema).map_err(AiClientError::Contract)?;
    let format = ResponseFormat::strict_schema("vocabulary_difficulty", schema.clone());
    let request = difficulty_assessment::user(
        &methodology.framework.reference_population,
        &methodology.levels,
        &methodology.calibration,
        &context.input,
        &metrics,
    );
    let messages = vec![
        ToolMessage::text(ToolRole::System, difficulty_assessment::SYSTEM),
        ToolMessage::text(ToolRole::User, request.to_string()),
    ];
    let max_tokens = 1700.min(config.context_tokens / 3);
    let budget = ContextBudget {
        window_tokens: config.context_tokens,
        reserve_tokens: 512,
    };
    if !budget.measure(&(&messages, &format), max_tokens)?.fits() {
        return Err(AiClientError::ContextBudget);
    }
    let reasoning = options
        .reasoning
        .map(|enabled| {
            if enabled {
                RealtimeReasoningMode::Enabled
            } else {
                RealtimeReasoningMode::Disabled
            }
        })
        .or_else(|| (config.model == "local-gguf").then_some(RealtimeReasoningMode::Disabled));
    let completion_options = CompletionOptions {
        max_completion_tokens: Some(max_tokens),
        reasoning,
        ..CompletionOptions::default()
    };
    let observer = InferenceObserver::new(worker, config, claim, options)?;
    worker.control().status.execution_started_at_ms = Some(now_ms());
    (observer.observer)(ToolSessionEvent::Request {
        turn: 1,
        payload: json!({"messages": &messages, "response_format": &format,
            "stream": completion_options.streaming, "reasoning": reasoning,
            "max_completion_tokens": max_tokens}),
    });
    let result = tokio::time::timeout(
        Duration::from_secs(u64::from(config.deadline_seconds)),
        client.complete_with_options(
            messages,
            &config.key,
            Some(&format),
            completion_options,
            |update| {
                (observer.observer)(ToolSessionEvent::Update(update));
            },
        ),
    )
    .await
    .unwrap_or(Err(AiClientError::Deadline));
    worker.control().status.execution_started_at_ms = None;
    let payload = match &result {
        Ok(content) => json!({"content": content}),
        Err(error) => json!({"error_class": error.class()}),
    };
    (observer.observer)(ToolSessionEvent::Response { turn: 1, payload });
    observer.check_capture()?;
    let output = result?;
    worker.event(
        "validating_result",
        "Validating ZDF metric values and rationales",
    );
    let value: Value = serde_json::from_str(&output).map_err(AiClientError::Json)?;
    validate_value(&schema, &value).map_err(AiClientError::Contract)?;
    let drafts: DifficultyMetricDrafts =
        serde_json::from_value(value).map_err(AiClientError::Json)?;
    validate_subjective_drafts(&metrics, &drafts).map_err(invalid_response)?;
    Ok(Proposal::Assess {
        drafts,
        input_sha256: research.input_sha256,
        attribution: Attribution {
            provider: "openai_compatible_native".into(),
            model: config.model.clone(),
            reasoning: reasoning.map(|mode| match mode {
                RealtimeReasoningMode::Auto => "auto".into(),
                RealtimeReasoningMode::Enabled => "enabled".into(),
                RealtimeReasoningMode::Disabled => "disabled".into(),
            }),
            contract: VOCABULARY_DIFFICULTY_CONTRACT.into(),
            supplementary: Vec::new(),
        },
    })
}

pub async fn settle(
    worker: &NativeRefinement,
    claim: &Claim,
    proposal: Proposal,
    latency_ms: u64,
) -> Result<Settlement, RefinementError> {
    let mut result = Settlement {
        outcome: JobOutcome::Completed,
        error: None,
        decision: None,
        committed: false,
    };
    let error = match proposal {
        Proposal::Assess {
            drafts,
            input_sha256,
            attribution,
        } => {
            worker.event(
                "persisting_refinement",
                "Committing fingerprint-bound ZDF assessment",
            );
            match worker
                .0
                .database
                .commit_difficulty_refinement(claim, input_sha256, drafts, attribution, latency_ms)
                .await
            {
                Ok(()) => {
                    result.committed = true;
                    return Ok(result);
                }
                Err(error) => error,
            }
        }
        Proposal::Unchanged => {
            worker.event("unchanged", "Current difficulty assessment retained");
            return Ok(result);
        }
        Proposal::Protected => RefinementError::Protected,
        Proposal::Stale => RefinementError::Conflict,
        Proposal::RepositoryFailure(error) => error,
    };
    match error {
        RefinementError::Invalid(message) => {
            result.outcome = JobOutcome::RetryScheduled;
            result.error = Some(message);
        }
        RefinementError::Protected => {
            result.outcome = JobOutcome::Deferred;
            result.error =
                Some("Reviewed difficulty assessment requires editorial replacement".into());
        }
        RefinementError::Conflict => {
            result.outcome = JobOutcome::RetryScheduled;
            result.error =
                Some("Difficulty input changed; reassess current lexical context".into());
        }
        error => return Err(error),
    }
    Ok(result)
}
