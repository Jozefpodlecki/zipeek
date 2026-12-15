use std::env;

use zipeek_ai_client::{CompletionOptions, ContextBudget, RealtimeReasoningMode};
use zipeek_ai_tools::{ToolExecutionLimits, ToolSessionOptions};
use zipeek_data_protocol::ModelProvenance;

use super::super::{proposal::invalid, workflow::Stage};
use crate::{
    digest::sha256_hex,
    error::{CompilerError, Result},
};

const PROVIDER: &str = "openai_compatible";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResearchMode {
    Local,
    Model,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnrichmentMode {
    Deferred,
    Inline,
}

#[derive(Clone, Copy, Default)]
pub struct StageReasoning {
    lexical: Option<RealtimeReasoningMode>,
    difficulty: Option<RealtimeReasoningMode>,
    examples: Option<RealtimeReasoningMode>,
    visual: Option<RealtimeReasoningMode>,
}

#[derive(Default)]
pub struct StageModels {
    research: Option<String>,
    difficulty: Option<String>,
    examples: Option<String>,
    visual: Option<String>,
}

pub struct ModelConfig {
    pub endpoint: String,
    pub model: String,
    pub api_key: String,
    pub tool_limits: ToolExecutionLimits,
    pub tool_options: ToolSessionOptions,
    pub output_tokens: Option<u32>,
    pub context_budget: ContextBudget,
    pub research_mode: ResearchMode,
    pub enrichment_mode: EnrichmentMode,
    pub concurrency: usize,
    pub stage_reasoning: StageReasoning,
    pub stage_models: StageModels,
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
    optional(name)?
        .map(|value| {
            value
                .parse::<u32>()
                .ok()
                .filter(|value| (min..=max).contains(value))
                .ok_or_else(|| invalid(format!("{name} must be an integer from {min} to {max}")))
        })
        .transpose()
}

fn stage_model(name: &str) -> Result<Option<String>> {
    let model = optional(name)?;
    if let Some(model) = &model
        && model.len() > 256
    {
        return Err(CompilerError::InvalidModelIdentifier { bytes: model.len() });
    }
    Ok(model)
}

fn reasoning_mode(
    name: &str,
    inherited: Option<RealtimeReasoningMode>,
) -> Result<Option<RealtimeReasoningMode>> {
    match optional(name)?.as_deref() {
        None => Ok(inherited),
        Some("auto") => Ok(None),
        Some("disabled") => Ok(Some(RealtimeReasoningMode::Disabled)),
        Some("enabled") => Ok(Some(RealtimeReasoningMode::Enabled)),
        _ => Err(invalid(format!("{name} must be auto, disabled or enabled"))),
    }
}

impl ModelConfig {
    pub fn from_env() -> Result<Self> {
        let reasoning = reasoning_mode("ZIPEEK_AI_REASONING", None)?;
        let stage_reasoning = StageReasoning {
            lexical: reasoning_mode("ZIPEEK_AI_LEXICAL_REASONING", reasoning)?,
            difficulty: reasoning_mode("ZIPEEK_AI_DIFFICULTY_REASONING", reasoning)?,
            examples: reasoning_mode("ZIPEEK_AI_EXAMPLES_REASONING", reasoning)?,
            visual: reasoning_mode("ZIPEEK_AI_VISUAL_REASONING", reasoning)?,
        };
        let stage_models = StageModels {
            research: stage_model("ZIPEEK_AI_RESEARCH_MODEL")?,
            difficulty: stage_model("ZIPEEK_AI_DIFFICULTY_MODEL")?,
            examples: stage_model("ZIPEEK_AI_EXAMPLES_MODEL")?,
            visual: stage_model("ZIPEEK_AI_VISUAL_MODEL")?,
        };
        let research_mode = match optional("ZIPEEK_AI_RESEARCH_MODE")?.as_deref() {
            None | Some("local") => ResearchMode::Local,
            Some("model") => ResearchMode::Model,
            _ => return Err(invalid("ZIPEEK_AI_RESEARCH_MODE must be local or model")),
        };
        let enrichment_mode = match optional("ZIPEEK_REFINEMENT_ENRICHMENT")?.as_deref() {
            None | Some("deferred") => EnrichmentMode::Deferred,
            Some("inline") => EnrichmentMode::Inline,
            _ => {
                return Err(invalid(
                    "ZIPEEK_REFINEMENT_ENRICHMENT must be deferred or inline",
                ));
            }
        };
        let concurrency = bounded("ZIPEEK_AI_CONCURRENCY", 1, 32)?.unwrap_or(4) as usize;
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
            window_tokens: bounded("ZIPEEK_AI_CONTEXT_TOKENS", 2048, u32::MAX)?.unwrap_or(20_000),
            reserve_tokens: bounded("ZIPEEK_AI_CONTEXT_RESERVE", 256, 4096)?.unwrap_or(1024),
        };
        let max_total_bytes = bounded("ZIPEEK_AI_RESEARCH_CONTEXT_BYTES", 2048, 262144)?
            .unwrap_or(64 * 1024) as usize;
        let max_result_bytes =
            bounded("ZIPEEK_AI_TOOL_RESULT_BYTES", 256, 65536)?.unwrap_or(4 * 1024) as usize;
        if max_result_bytes > max_total_bytes {
            return Err(invalid(
                "ZIPEEK_AI_TOOL_RESULT_BYTES exceeds the research context byte budget",
            ));
        }
        let api_key = match env::var("ZIPEEK_AI_KEY") {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => String::new(),
            Err(_) => return Err(invalid("ZIPEEK_AI_KEY is not valid text")),
        };
        let tool_tokens = bounded("ZIPEEK_AI_TOOL_TOKENS", 1, u32::MAX)?;
        let output_tokens = bounded("ZIPEEK_AI_OUTPUT_TOKENS", 1, u32::MAX)?;
        context_budget.measure(&(), tool_tokens.unwrap_or(2048))?;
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
                max_rounds: 6,
                max_calls: 8,
                max_result_bytes,
                max_total_bytes,
            },
            tool_options: ToolSessionOptions {
                final_response_format: None,
                final_reasoning: None,
                streaming,
                reasoning,
                require_initial_tool,
                retry_empty_turn: true,
                context_budget: Some(context_budget),
                max_completion_tokens: tool_tokens,
            },
            context_budget,
            output_tokens,
            research_mode,
            enrichment_mode,
            concurrency,
            stage_reasoning,
            stage_models,
        })
    }

    pub fn completion_options(&self, stage: Stage) -> CompletionOptions {
        CompletionOptions {
            streaming: self.tool_options.streaming,
            reasoning: match stage {
                Stage::Lexical => self.stage_reasoning.lexical,
                Stage::Difficulty => self.stage_reasoning.difficulty,
                Stage::Examples => self.stage_reasoning.examples,
                Stage::VisualRepresentation => self.stage_reasoning.visual,
                _ => self.tool_options.reasoning,
            },
            max_completion_tokens: self.output_tokens,
        }
    }

    pub fn model_for(&self, stage: Stage) -> &str {
        let selected = match stage {
            Stage::Research => self.stage_models.research.as_deref(),
            Stage::Difficulty => self.stage_models.difficulty.as_deref(),
            Stage::Examples => self.stage_models.examples.as_deref(),
            Stage::VisualRepresentation => self.stage_models.visual.as_deref(),
            _ => None,
        };
        selected.unwrap_or(&self.model)
    }

    pub fn provenance_for(&self, stage: Stage) -> ModelProvenance {
        ModelProvenance {
            provider: PROVIDER.into(),
            model: self.model_for(stage).to_owned(),
        }
    }

    pub fn provenance(&self) -> ModelProvenance {
        self.provenance_for(Stage::Lexical)
    }

    pub fn endpoint_digest(&self) -> String {
        sha256_hex(self.endpoint.trim_end_matches('/').as_bytes())
    }
}
