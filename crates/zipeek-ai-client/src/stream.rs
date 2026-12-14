use crate::TextCompletionOutcome;
use serde_json::Value;
use std::mem::take;

use std::str::from_utf8;

use serde::Deserialize;

use crate::diagnostics::{Usage, finish_reason, log_usage};
use crate::tools::{ToolCallAccumulator, ToolCallDelta};
use crate::{AiClientError, AiFailure};
use zipeek_ai_protocol::tool_calling::{ToolFinishReason, ToolMessage, ToolRole, ToolTurn};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreamUpdate {
    Content(String),
    Reasoning { received_chars: usize },
}

#[derive(Deserialize)]
struct StreamEvent {
    #[serde(default)]
    choices: Vec<StreamChoice>,
    error: Option<Value>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct StreamChoice {
    #[serde(default)]
    index: usize,
    #[serde(default)]
    delta: Option<StreamDelta>,
    #[serde(default)]
    message: Option<StreamDelta>,
    finish_reason: Option<String>,
}

#[derive(Deserialize, Default)]
struct StreamDelta {
    reasoning_chars: Option<usize>,
    content: Option<String>,
    reasoning_content: Option<String>,
    reasoning: Option<String>,
    tool_calls: Option<Vec<ToolCallDelta>>,
}

const MAX_EVENT_BYTES: usize = 1024 * 1024;
const MAX_OUTPUT_BYTES: usize = 4 * 1024 * 1024;

#[derive(Default)]
pub(super) struct SseDecoder {
    pending: Vec<u8>,
    data_lines: Vec<String>,
    data_bytes: usize,
    content: String,
    done: bool,
    completed: bool,
    reasoning_chars: usize,
    tool_mode: bool,
    tools: ToolCallAccumulator,
    finish_reason: Option<String>,
    usage: Option<Usage>,
}

impl SseDecoder {
    pub fn for_tools() -> Self {
        Self {
            tool_mode: true,
            ..Self::default()
        }
    }
    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn push<F: FnMut(StreamUpdate)>(
        &mut self,
        bytes: &[u8],
        on_delta: &mut F,
    ) -> Result<(), AiClientError> {
        let mut remaining = bytes;
        while let Some(position) = remaining.iter().position(|byte| *byte == b'\n') {
            self.pending.extend_from_slice(&remaining[..=position]);
            if self.pending.len() > MAX_EVENT_BYTES {
                return Err(AiClientError::Message(
                    "AI streamed an excessively large event".to_owned(),
                ));
            }
            let mut line = take(&mut self.pending);
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            let line = from_utf8(&line).map_err(|_| {
                AiClientError::Message("AI stream contains invalid UTF-8".to_owned())
            })?;
            if line.is_empty() {
                self.dispatch(on_delta)?;
            } else if let Some(data) = line.strip_prefix("data:") {
                let data = data.strip_prefix(' ').unwrap_or(data);
                self.data_bytes = self.data_bytes.saturating_add(data.len() + 1);
                if self.data_bytes > MAX_EVENT_BYTES {
                    return Err(AiClientError::Message(
                        "AI streamed an excessively large event".to_owned(),
                    ));
                }
                self.data_lines.push(data.to_owned());
            }
            if self.done {
                return Ok(());
            }
            remaining = &remaining[position + 1..];
        }
        self.pending.extend_from_slice(remaining);
        if self.pending.len() > MAX_EVENT_BYTES {
            return Err(AiClientError::Message(
                "AI streamed an excessively large event".to_owned(),
            ));
        }
        Ok(())
    }

    fn dispatch<F: FnMut(StreamUpdate)>(&mut self, on_delta: &mut F) -> Result<(), AiClientError> {
        if self.data_lines.is_empty() {
            return Ok(());
        }
        let data = self.data_lines.join("\n");
        self.data_lines.clear();
        self.data_bytes = 0;
        if data.trim() == "[DONE]" {
            self.done = true;
            return Ok(());
        }
        let event: StreamEvent = serde_json::from_str(&data).map_err(AiClientError::Json)?;
        if let Some(usage) = event.usage {
            self.usage = Some(usage);
        }
        if let Some(error) = event.error {
            let failure = AiFailure::stream_response(&error);
            tracing::warn!(
                class = ?failure.class,
                content_bytes = self.content.len(),
                reasoning_chars = self.reasoning_chars,
                "Provider stream error"
            );
            return Err(AiClientError::Provider(failure));
        }
        if self.tool_mode && event.choices.len() > 1 {
            return Err(AiClientError::Message(
                "AI tool stream contains multiple choices".into(),
            ));
        }
        let Some(choice) = event.choices.into_iter().next() else {
            return Ok(());
        };
        if self.tool_mode && (self.completed || choice.index != 0) {
            return Err(AiClientError::Message(
                "AI tool stream contains data after completion or an invalid choice index".into(),
            ));
        }
        if let Some(reason) = &choice.finish_reason {
            tracing::debug!(
                finish_reason = finish_reason(Some(reason.as_str())),
                "Provider sent finish reason"
            );
            if !self.tool_mode && reason == "tool_calls" {
                return Err(AiClientError::Message(
                    "AI returned a tool completion to a text-only request".into(),
                ));
            }
            if reason == "length" {
                tracing::warn!(
                    content_bytes = self.content.len(),
                    reasoning_chars = self.reasoning_chars,
                    "Provider exhausted output token budget"
                );
                log_usage(self.usage.as_ref());
                return Err(AiClientError::OutputLimit);
            }
        }
        let delta = choice.delta.or(choice.message).unwrap_or_default();
        if let Some(count) = delta
            .reasoning_chars
            .filter(|count| *count > self.reasoning_chars)
        {
            self.reasoning_chars = count;
            on_delta(StreamUpdate::Reasoning {
                received_chars: count,
            });
        }
        if let Some(calls) = delta.tool_calls {
            if !self.tool_mode && !calls.is_empty() {
                return Err(AiClientError::Message("AI returned tool calls to a text-only request; use the tool-capable client API".into()));
            }
            for call in calls {
                self.tools.push(call)?;
            }
        }
        if let Some(text) = delta.content.filter(|text| !text.is_empty()) {
            if self.content.len().saturating_add(text.len()) > MAX_OUTPUT_BYTES {
                return Err(AiClientError::Message(
                    "AI response exceeded the maximum supported size".to_owned(),
                ));
            }
            self.content.push_str(&text);
            on_delta(StreamUpdate::Content(text));
        }
        if let Some(reasoning) = delta
            .reasoning_content
            .or(delta.reasoning)
            .filter(|text| !text.is_empty())
        {
            self.reasoning_chars = self
                .reasoning_chars
                .saturating_add(reasoning.chars().count());
            on_delta(StreamUpdate::Reasoning {
                received_chars: self.reasoning_chars,
            });
        }
        if let Some(reason) = choice.finish_reason {
            self.finish_reason = Some(reason);
            self.completed = true;
        }
        Ok(())
    }

    pub fn finish_turn<F: FnMut(StreamUpdate)>(
        mut self,
        on_delta: &mut F,
    ) -> Result<ToolTurn, AiClientError> {
        if !self.done {
            if !self.pending.is_empty() {
                self.push(b"\n", on_delta)?;
            }
            self.dispatch(on_delta)?;
        }
        let finish_reason = match self.finish_reason.as_deref() {
            Some("stop") => ToolFinishReason::Stop,
            Some("tool_calls") => ToolFinishReason::ToolCalls,
            _ => {
                return Err(AiClientError::Message(
                    "AI tool stream has no supported finish reason".into(),
                ));
            }
        };
        let tool_calls = self.tools.finish()?;
        tracing::info!(finish_reason = ?finish_reason, content_bytes = self.content.len(),
            reasoning_chars = self.reasoning_chars, tool_calls = tool_calls.len(),
            "Streamed tool completion finished");
        log_usage(self.usage.as_ref());
        Ok(ToolTurn {
            message: ToolMessage {
                role: ToolRole::Assistant,
                content: (!self.content.is_empty()).then_some(self.content),
                tool_calls,
                tool_call_id: None,
            },
            finish_reason,
        })
    }

    pub fn finish<F: FnMut(StreamUpdate)>(self, on_delta: &mut F) -> Result<String, AiClientError> {
        self.finish_text_outcome(on_delta)?.into_text()
    }

    pub fn finish_text_outcome<F: FnMut(StreamUpdate)>(
        mut self,
        on_delta: &mut F,
    ) -> Result<TextCompletionOutcome, AiClientError> {
        if !self.done {
            if !self.pending.is_empty() {
                self.push(b"\n", on_delta)?;
            }
            self.dispatch(on_delta)?;
        }
        if !self.done && !self.completed {
            return Err(AiClientError::Message(
                "AI stream ended before completion".to_owned(),
            ));
        }
        tracing::info!(
            finish_reason = finish_reason(self.finish_reason.as_deref()),
            content_bytes = self.content.len(),
            reasoning_chars = self.reasoning_chars,
            "Streamed text completion finished"
        );
        log_usage(self.usage.as_ref());
        if self.content.trim().is_empty() {
            if self.finish_reason.as_deref() == Some("stop") {
                return Ok(TextCompletionOutcome::EmptyStop {
                    reasoning_chars: self.reasoning_chars,
                });
            }
            return Err(AiClientError::Message(format!(
                "AI returned no text response (finish_reason={}, reasoning_chars={})",
                finish_reason(self.finish_reason.as_deref()),
                self.reasoning_chars
            )));
        }
        Ok(TextCompletionOutcome::Completed(
            self.content.trim().to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{SseDecoder, StreamUpdate};
    use serde_json::json;

    #[test]
    fn provider_empty_tool_error_is_recoverable_without_exposing_payload() {
        let mut decoder = SseDecoder::for_tools();
        let data = b"data: {\"error\":{\"code\":\"empty_completion\",\"message\":\"private payload\"}}\n\n";
        let error = decoder.push(data, &mut |_| {}).unwrap_err();
        assert!(error.is_empty_tool_completion());
        assert!(!error.to_string().contains("private payload"));
    }

    #[test]
    fn tools_assemble_fragmented_names_arguments_utf8_and_out_of_order_indices() {
        let deltas = [
            json!({"tool_calls":[{"index":1,"id":"call-b","type":"function","function":{"name":"lookup","arguments":"{\"word\":\"中文\"}"}}]}),
            json!({"tool_calls":[{"index":0,"id":"call-a","type":"function","function":{"name":"look","arguments":"{\"id\":"}}]}),
            json!({"tool_calls":[{"index":0,"function":{"name":"up","arguments":"2}"}}]}),
        ];
        let mut bytes = Vec::new();
        for delta in deltas {
            bytes.extend_from_slice(
                format!(
                    "data: {}\n\n",
                    json!({"choices":[{"index":0,"delta":delta,"finish_reason":null}]})
                )
                .as_bytes(),
            );
        }
        bytes.extend_from_slice(b"data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}]}\n\ndata: [DONE]\n\n");
        let mut decoder = SseDecoder::for_tools();
        for byte in bytes {
            decoder.push(&[byte], &mut |_| {}).unwrap();
        }
        let turn = decoder.finish_turn(&mut |_| {}).unwrap();
        turn.validate().unwrap();
        assert_eq!(turn.message.tool_calls[0].id, "call-a");
        assert_eq!(turn.message.tool_calls[0].function.name, "lookup");
        assert_eq!(turn.message.tool_calls[0].function.arguments, "{\"id\":2}");
        assert_eq!(
            turn.message.tool_calls[1].function.arguments,
            "{\"word\":\"中文\"}"
        );
        assert!(turn.message.content.is_none());
    }

    #[test]
    fn tools_reject_changed_ids_missing_completion_and_late_calls() {
        let initial = b"data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"first\",\"type\":\"function\",\"function\":{\"name\":\"lookup\",\"arguments\":\"{}\"}}]}}]}\n\n";
        let mut decoder = SseDecoder::for_tools();
        decoder.push(initial, &mut |_| {}).unwrap();
        assert!(decoder.finish_turn(&mut |_| {}).is_err());
        let mut decoder = SseDecoder::for_tools();
        decoder.push(initial, &mut |_| {}).unwrap();
        assert!(decoder.push(b"data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"other\"}]}}]}\n\n", &mut |_| {}).is_err());
        let mut decoder = SseDecoder::for_tools();
        decoder.push(b"data: {\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}]}\n\n", &mut |_| {}).unwrap();
        assert!(decoder.push(initial, &mut |_| {}).is_err());
    }

    #[test]
    fn rejects_oversized_event_across_short_lines() {
        let mut decoder = SseDecoder::default();
        let line = b"data: abcdefghijklmnopqrstuvwxyz\n";
        let mut rejected = false;
        for _ in 0..(super::MAX_EVENT_BYTES / 24 + 1) {
            if decoder.push(line, &mut |_| {}).is_err() {
                rejected = true;
                break;
            }
        }
        assert!(rejected);
    }

    #[test]
    fn fragmented_unicode_and_multiline_events() {
        let mut reader = SseDecoder::default();
        let mut deltas = Vec::new();
        let bytes = "data: {\"choices\":[{\"delta\":{\"content\":\"你好\"}}]}\r\n\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"，世界\"}}]}\n\ndata: [DONE]\n\n".as_bytes();
        for chunk in bytes.chunks(2) {
            reader.push(chunk, &mut |delta| deltas.push(delta)).unwrap();
        }
        assert!(reader.is_done());
        assert_eq!(reader.finish(&mut |_| {}).unwrap(), "你好，世界");
        assert_eq!(
            deltas,
            [
                StreamUpdate::Content("你好".to_owned()),
                StreamUpdate::Content("，世界".to_owned())
            ]
        );
    }

    #[test]
    fn accepts_many_small_events_in_one_large_transport_chunk() {
        let mut decoder = SseDecoder::default();
        let event = "data: {\"choices\":[{\"delta\":{\"content\":\"a\"}}]}\n\n";
        let data = event.repeat(super::MAX_EVENT_BYTES / event.len() + 1);
        decoder.push(data.as_bytes(), &mut |_| {}).unwrap();
        decoder.push(b"data: [DONE]\n\n", &mut |_| {}).unwrap();
        assert!(!decoder.finish(&mut |_| {}).unwrap().is_empty());
    }

    #[test]
    fn reasoning_counts_do_not_leak_reasoning_text() {
        let mut reader = SseDecoder::default();
        let mut updates = Vec::new();
        let data = "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"thinking\"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"答案\"}}]}\n\ndata: [DONE]\n\n";
        reader
            .push(data.as_bytes(), &mut |event| updates.push(event))
            .unwrap();
        assert_eq!(reader.finish(&mut |_| {}).unwrap(), "答案");
        assert_eq!(
            updates,
            vec![
                StreamUpdate::Reasoning { received_chars: 8 },
                StreamUpdate::Content("答案".to_owned()),
            ]
        );
    }

    #[test]
    fn catches_truncation_and_bad_json() {
        let mut reader = SseDecoder::default();
        reader
            .push(
                b"data: {\"choices\":[{\"delta\":{\"content\":\"hello\"}}]}\n\n",
                &mut |_| {},
            )
            .unwrap();
        assert!(
            reader
                .finish(&mut |_| {})
                .unwrap_err()
                .to_string()
                .contains("before completion")
        );
        let mut reader = SseDecoder::default();
        assert!(
            reader
                .push(b"data: {bad}\n\n", &mut |_| {})
                .unwrap_err()
                .to_string()
                .contains("malformed")
        );
    }

    #[test]
    fn accepts_finish_reason_without_done_marker() {
        let mut reader = SseDecoder::default();
        reader.push(b"data: {\"choices\":[{\"delta\":{\"content\":\"ok\"}}]}\n\ndata: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n", &mut |_| {}).unwrap();
        assert_eq!(reader.finish(&mut |_| {}).unwrap(), "ok");
    }

    #[test]
    fn accepts_count_only_reasoning_progress_without_returning_reasoning_text() {
        let mut reader = SseDecoder::default();
        let mut updates = Vec::new();
        reader.push(b"data: {\"choices\":[{\"delta\":{\"reasoning_chars\":42}}]}\n\ndata: {\"choices\":[{\"delta\":{\"reasoning_chars\":40}}]}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"ok\"},\"finish_reason\":\"stop\"}]}\n\n", &mut |update| updates.push(update)).unwrap();
        assert_eq!(reader.finish(&mut |_| {}).unwrap(), "ok");
        assert_eq!(
            updates,
            vec![
                StreamUpdate::Reasoning { received_chars: 42 },
                StreamUpdate::Content("ok".into())
            ]
        );
    }

    #[test]
    fn clean_text_stop_is_distinct_from_missing_or_truncated_response() {
        let mut decoder = SseDecoder::default();
        let data = b"data: {\"choices\":[{\"index\":0,\"delta\":{\"reasoning_content\":\"abc\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
        decoder.push(data, &mut |_| {}).unwrap();
        let outcome = decoder.finish_text_outcome(&mut |_| {}).unwrap();
        assert_eq!(
            outcome,
            crate::TextCompletionOutcome::EmptyStop { reasoning_chars: 3 }
        );
        assert!(outcome.into_text().is_err());
        let mut decoder = SseDecoder::default();
        decoder.push(b"data: [DONE]\n\n", &mut |_| {}).unwrap();
        assert!(decoder.finish_text_outcome(&mut |_| {}).is_err());
    }
}
