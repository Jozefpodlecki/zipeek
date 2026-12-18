use serde::Deserialize;
use serde_json::json;
use std::time::Duration;
use zipeek_ai_client::*;
use zipeek_ai_protocol::prompts::visual_representation as prompt;
use zipeek_ai_tools::*;
use zipeek_db::refinement::*;

use super::super::{
    NativeRefinement, RunOptions, observer::InferenceObserver, state::now_ms,
};
use super::Settlement;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Response {
    assessment: Option<VisualAssessmentDraft>,
}

pub enum Proposal {
    Assess {
        draft: VisualAssessmentDraft,
        input_sha256: String,
        attribution: Attribution,
    },
    Retained,
    Deferred(String),
}

pub async fn research(
    worker: &NativeRefinement,
    client: &AiClient,
    config: &WorkerConfig,
    claim: &Claim,
    options: &RunOptions,
) -> Result<Proposal, AiClientError> {
    worker.event(
        "loading_visual",
        "Loading exact sense, methodology and bounded registry candidates",
    );

    let research = worker
        .0
        .database
        .visual_research(claim)
        .await
        .map_err(|error| AiClientError::Message(error.to_string()))?;

    if research.revision != claim.revision {
        return Err(AiClientError::Provider(AiFailure::new(
            AiFailureClass::Transient,
            "Visual input revision changed",
        )));
    }

    worker.control().status.headword = Some(research.entry.simplified.clone());

    if let Some(existing) = &research.existing {
        if existing.input_current {
            return Ok(Proposal::Retained);
        }

        if existing.review_status == ReviewStatus::Reviewed
            || existing
                .representations
                .iter()
                .any(|link| link.association.review_status == ReviewStatus::Reviewed)
        {
            return Ok(Proposal::Deferred(
                "Reviewed visual assessment requires editorial replacement".into(),
            ));
        }
    }

    let method = &research.methodology;

    let schema = prompt::schema(
        method.max_subject_chars as usize,
        method.max_rationale_chars as usize,
        method.max_family_memberships as usize,
        method.max_representations as usize,
        100,
        1000,
    );

    validate_schema(&schema).map_err(AiClientError::Contract)?;

    let format = ResponseFormat::strict_schema("visual_assessment", schema.clone());

    let messages = vec![
        ToolMessage::text(ToolRole::System, prompt::SYSTEM),
        ToolMessage::text(
            ToolRole::User,
            prompt::user(method, &research.discovery, &research.input).to_string(),
        ),
    ];

    let max_tokens = 4096.min(config.context_tokens / 3);

    let budget = ContextBudget {
        window_tokens: config.context_tokens,
        reserve_tokens: 512,
    };

    if !budget.measure(&(&messages, &format), max_tokens)?.fits() {
        return Err(AiClientError::ContextBudget);
    }

    let reasoning = options.reasoning.map(|enabled| {
        if enabled {
            RealtimeReasoningMode::Enabled
        } else {
            RealtimeReasoningMode::Disabled
        }
    });

    let completion = CompletionOptions {
        max_completion_tokens: Some(max_tokens),
        reasoning,
        ..Default::default()
    };

    let observer = InferenceObserver::new(worker, config, claim, options)?;

    worker.control().status.execution_started_at_ms = Some(now_ms());

    (observer.observer)(ToolSessionEvent::Request {
        turn: 1,
        payload: json!({
            "messages": &messages,
            "response_format": &format,
            "stream": completion.streaming,
            "reasoning": reasoning,
            "max_completion_tokens": max_tokens,
        }),
    });

    let result = tokio::time::timeout(
        Duration::from_secs(u64::from(config.deadline_seconds)),
        client.complete_with_options(
            messages,
            &config.key,
            Some(&format),
            completion,
            |update| {
                (observer.observer)(ToolSessionEvent::Update(update));
            },
        ),
    )
    .await
    .unwrap_or(Err(AiClientError::Deadline));

    worker.control().status.execution_started_at_ms = None;

    (observer.observer)(ToolSessionEvent::Response {
        turn: 1,
        payload: match &result {
            Ok(text) => json!({ "content": text }),
            Err(error) => json!({ "error_class": error.class() }),
        },
    });

    observer.check_capture()?;

    let value = serde_json::from_str(&result?).map_err(AiClientError::Json)?;

    validate_value(&schema, &value).map_err(AiClientError::Contract)?;

    let response: Response =
        serde_json::from_value(value).map_err(AiClientError::Json)?;

    let Some(mut draft) = response.assessment else {
        return Ok(Proposal::Deferred(
            "Visual evidence remains unresolved; no negative assessment recorded".into(),
        ));
    };

    draft.canonicalize();

    draft.validate_shape(method).map_err(|error| {
        AiClientError::Provider(AiFailure::new(
            AiFailureClass::InvalidResponse,
            error.to_string(),
        ))
    })?;

    if draft
        .representations
        .iter()
        .flat_map(|representation| &representation.existing_family_ids)
        .any(|id| !research.family_ids.contains(id))
    {
        return Err(AiClientError::Provider(AiFailure::new(
            AiFailureClass::InvalidResponse,
            "Visual family was not supplied by discovery",
        )));
    }

    Ok(Proposal::Assess {
        draft,
        input_sha256: research.input_sha256,
        attribution: Attribution {
            provider: "openai_compatible_native".into(),
            model: config.model.clone(),
            reasoning: options.reasoning.map(|enabled| {
                if enabled {
                    "enabled".into()
                } else {
                    "disabled".into()
                }
            }),
            contract: VISUAL_INPUT_CONTRACT.into(),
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

    match proposal {
        Proposal::Retained => {
            worker.event(
                "visual_current",
                "Current fingerprint-bound assessment retained",
            );
        }

        Proposal::Deferred(reason) => {
            result.outcome = JobOutcome::Deferred;
            result.error = Some(reason);
        }

        Proposal::Assess {
            draft,
            input_sha256,
            attribution,
        } => {
            worker.event(
                "persisting_visual",
                "Committing revision-checked visual proposal",
            );

            match worker
                .0
                .database
                .commit_visual_refinement(
                    claim,
                    input_sha256,
                    draft,
                    attribution,
                    latency_ms,
                )
                .await
            {
                Ok(()) => {
                    result.committed = true;

                    worker.event(
                        "visual_persisted",
                        "Visual assessment committed pending review",
                    );
                }

                Err(RefinementError::Protected) => {
                    result.outcome = JobOutcome::Deferred;
                    result.error = Some("Reviewed visual record protected".into());
                }

                Err(error) => {
                    result.outcome = JobOutcome::RetryScheduled;
                    result.error = Some(error.to_string());
                }
            }
        }
    }

    Ok(result)
}