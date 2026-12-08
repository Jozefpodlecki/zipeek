use serde::Serialize;

use crate::{AiClientError, ContextBudget};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilitySupport {
    Unknown,
    Unsupported,
    Observed,
}

#[derive(Clone, Debug, Serialize)]
pub struct ProviderCapabilities {
    pub configured_context_tokens: u32,
    pub provider_context_tokens: Option<u32>,
    pub configured_output_tokens: Option<u32>,
    pub native_tools: CapabilitySupport,
    pub parallel_tool_calls: CapabilitySupport,
    pub strict_structured_output: CapabilitySupport,
    pub streaming: CapabilitySupport,
    pub reasoning_control: CapabilitySupport,
    pub token_usage: CapabilitySupport,
    pub exact_token_counting: CapabilitySupport,
    pub reasoning_replay: CapabilitySupport,
    pub native_compaction: CapabilitySupport,
}

impl ProviderCapabilities {
    pub fn configured(
        budget: ContextBudget,
        output_tokens: Option<u32>,
    ) -> Result<Self, AiClientError> {
        budget.measure(&(), output_tokens.unwrap_or(2048))?;
        Ok(Self {
            configured_context_tokens: budget.window_tokens,
            provider_context_tokens: None,
            configured_output_tokens: output_tokens,
            native_tools: CapabilitySupport::Unknown,
            parallel_tool_calls: CapabilitySupport::Unknown,
            strict_structured_output: CapabilitySupport::Unknown,
            streaming: CapabilitySupport::Unknown,
            reasoning_control: CapabilitySupport::Unknown,
            token_usage: CapabilitySupport::Unknown,
            exact_token_counting: CapabilitySupport::Unknown,
            reasoning_replay: CapabilitySupport::Unknown,
            native_compaction: CapabilitySupport::Unknown,
        })
    }
}
