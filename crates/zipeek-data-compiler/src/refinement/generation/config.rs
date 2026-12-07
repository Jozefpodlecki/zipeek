use std::env;

use zipeek_ai_client::{CompletionOptions, ContextBudget, RealtimeReasoningMode};
use zipeek_ai_tools::{ToolExecutionLimits, ToolSessionOptions};
use zipeek_data_protocol::ModelProvenance;

use crate::{digest::sha256_hex, error::{CompilerError, Result}};
use super::super::proposal::invalid;

const PROVIDER: &str = "openai_compatible";

pub struct ModelConfig {
    pub endpoint: String,
    pub model: String,
    pub api_key: String,
    pub tool_limits: ToolExecutionLimits,
    pub tool_options: ToolSessionOptions,
    pub output_tokens: Option<u32>,
    pub context_budget: ContextBudget,
}

fn optional(name: &str) -> Result<Option<String>> {
    match env::var(name) {
        Ok(value) if !value.trim().is_empty() => Ok(Some(value.trim().to_owned())),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(None),
        Err(_) => Err(invalid(format!("{name} is not valid text"))),
    }
}

fn required(name: &str) -> Result<String> {
    optional(name)?.ok_or_else(|| invalid(format!("configure {name} before refinement")))
}

fn bounded(name: &str, min: u32, max: u32) -> Result<Option<u32>> {
    optional(name)?.map(|value| {
        value.parse::<u32>().ok().filter(|value| (min..=max).contains(value))
            .ok_or_else(|| invalid(format!("{name} must be an integer from {min} to {max}")))
    }).transpose()
}

impl ModelConfig {
    pub fn from_env() -> Result<Self> {
        let reasoning = match optional("ZIPEEK_AI_REASONING")?.as_deref() {
            None | Some("auto") => None,
            Some("disabled") => Some(RealtimeReasoningMode::Disabled),
            Some("enabled") => Some(RealtimeReasoningMode::Enabled),
            _ => return Err(invalid("ZIPEEK_AI_REASONING must be auto, disabled or enabled")),
        };
        let streaming = match optional("ZIPEEK_AI_STREAMING")?.as_deref() {
            None | Some("true") | Some("1") => true,
            Some("false") | Some("0") => false,
            _ => return Err(invalid("ZIPEEK_AI_STREAMING must be true or false")),
        };
        let require_initial_tool = match optional("ZIPEEK_AI_REQUIRE_TOOL")?.as_deref() {
            None | Some("true") | Some("1") => true,
            Some("false") | Some("0") => false,
            _ => return Err(invalid("ZIPEEK_AI_REQUIRE_TOOL must be true or false")),
        };
        let context_budget = ContextBudget {
            window_tokens: bounded("ZIPEEK_AI_CONTEXT_TOKENS", 2048, 20000)?.unwrap_or(20_000),
            reserve_tokens: bounded("ZIPEEK_AI_CONTEXT_RESERVE", 256, 4096)?.unwrap_or(1024),
        };
        let max_total_bytes = bounded("ZIPEEK_AI_RESEARCH_CONTEXT_BYTES", 2048, 262144)?
            .unwrap_or(64 * 1024) as usize;
        let max_result_bytes = bounded("ZIPEEK_AI_TOOL_RESULT_BYTES", 256, 65536)?
            .unwrap_or(4 * 1024) as usize;
        if max_result_bytes > max_total_bytes {
            return Err(invalid("ZIPEEK_AI_TOOL_RESULT_BYTES exceeds the research context byte budget"));
        }
        let api_key = match env::var("ZIPEEK_AI_KEY") {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => String::new(),
            Err(_) => return Err(invalid("ZIPEEK_AI_KEY is not valid text")),
        };
        let tool_tokens = bounded("ZIPEEK_AI_TOOL_TOKENS", 64, 16384)?.unwrap_or(2048);
        let output_tokens = bounded("ZIPEEK_AI_OUTPUT_TOKENS", 64, 16384)?;
        context_budget.measure(&(), tool_tokens)?;
        if let Some(tokens) = output_tokens {
            context_budget.measure(&(), tokens)?;
        }
        let model = required("ZIPEEK_AI_MODEL")?;
        if model.len() > 256 {
            return Err(CompilerError::InvalidModelIdentifier { bytes: model.len() });
        }
        Ok(Self {
            endpoint: required("ZIPEEK_AI_ENDPOINT")?,
            model,
            api_key,
            tool_limits: ToolExecutionLimits {
                max_rounds: 6, max_calls: 8, max_result_bytes, max_total_bytes,
            },
            tool_options: ToolSessionOptions {
                streaming, reasoning, require_initial_tool, retry_empty_turn: true,
                context_budget: Some(context_budget),
                max_completion_tokens: tool_tokens,
            },
            context_budget,
            output_tokens,
        })
    }

    pub fn completion_options(&self, default_tokens: u32) -> CompletionOptions {
        CompletionOptions {
            streaming: self.tool_options.streaming,
            reasoning: self.tool_options.reasoning,
            max_completion_tokens: Some(self.output_tokens.unwrap_or(default_tokens)),
        }
    }

    pub fn provenance(&self) -> ModelProvenance {
        ModelProvenance { provider: PROVIDER.into(), model: self.model.clone() }
    }

    pub fn endpoint_digest(&self) -> String {
        sha256_hex(self.endpoint.trim_end_matches('/').as_bytes())
    }
}
