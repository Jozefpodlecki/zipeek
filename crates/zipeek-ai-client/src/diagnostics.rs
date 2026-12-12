use crate::StreamUpdate;
use serde::Deserialize;
use std::time::Instant;

#[derive(Debug, Deserialize, Default)]
pub(super) struct Usage {
    pub prompt_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
}

pub(super) fn log_usage(usage: Option<&Usage>) {
    if let Some(usage) = usage {
        tracing::info!(
            prompt_tokens = ?usage.prompt_tokens,
            completion_tokens = ?usage.completion_tokens,
            total_tokens = ?usage.total_tokens,
            "Provider token usage"
        );
    } else {
        tracing::debug!("Provider did not report token usage");
    }
}

pub(super) fn finish_reason(reason: Option<&str>) -> &'static str {
    match reason {
        Some("stop") => "stop",
        Some("length") => "length",
        Some("tool_calls") => "tool_calls",
        Some("content_filter") => "content_filter",
        Some("function_call") => "function_call",
        Some(_) => "other",
        None => "missing",
    }
}

pub(super) struct StreamActivity {
    content_bytes: usize,
    reasoning_chars: usize,
    last_reported: usize,
    #[cfg(not(target_arch = "wasm32"))]
    started: Instant,
}

impl Default for StreamActivity {
    fn default() -> Self {
        Self {
            content_bytes: 0,
            reasoning_chars: 0,
            last_reported: 0,
            #[cfg(not(target_arch = "wasm32"))]
            started: Instant::now(),
        }
    }
}

impl StreamActivity {
    pub fn observe(&mut self, update: &StreamUpdate) {
        match update {
            StreamUpdate::Content(text) => {
                self.content_bytes = self.content_bytes.saturating_add(text.len());
            }
            StreamUpdate::Reasoning { received_chars } => {
                self.reasoning_chars = self.reasoning_chars.max(*received_chars);
            }
        }
        let activity = self.content_bytes.saturating_add(self.reasoning_chars);
        if activity == 0
            || (self.last_reported != 0 && activity.saturating_sub(self.last_reported) < 2048)
        {
            return;
        }
        let first = self.last_reported == 0;
        self.last_reported = activity;
        #[cfg(not(target_arch = "wasm32"))]
        let elapsed_ms = Some(self.started.elapsed().as_millis() as u64);
        #[cfg(target_arch = "wasm32")]
        let elapsed_ms: Option<u64> = None;
        tracing::debug!(first, content_bytes = self.content_bytes, reasoning_chars = self.reasoning_chars,
            elapsed_ms = ?elapsed_ms, "Inference activity (counts only)");
    }
}
