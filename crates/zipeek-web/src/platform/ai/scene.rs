use web_sys::console::log_1;
use zipeek_ai_protocol::failure::{AiFailure, AiFailureClass};

use web_sys::console::error_1;
use web_sys::console::info_1;
use web_sys::console::warn_1;
use zipeek_ai_protocol::image_scene::json_schema;

use serde::Serialize;
use serde_json::Value;
use zipeek_ai_client::{AiClient, ResponseFormat};

use super::AiRuntime;

impl AiRuntime {
    pub async fn complete_scene<M: Serialize>(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<M>,
    ) -> Result<String, AiFailure> {
        if model.trim().is_empty() {
            return Err(AiFailure::new(
                AiFailureClass::Permanent,
                "Choose an AI model in Settings before generating exercises",
            ));
        }
        let messages = messages
            .into_iter()
            .map(serde_json::to_value)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| {
                AiFailure::new(
                    AiFailureClass::Permanent,
                    "Could not serialize image scene messages",
                )
            })?;
        let schema = ResponseFormat::strict_schema("image_scene", json_schema());
        let native = self.capability.enabled();
        let transport = if native { "desktop" } else { "browser_sse" };
        info_1(&format!(
        "[ai.scene] start transport={transport} schema=image_scene strict=true output_budget=1024"
    ).into());
        let result = if native {
            self.capability
                .complete(
                    endpoint,
                    model,
                    messages,
                    &self.api_key_for_request(),
                    Some(serde_json::to_value(&schema).map_err(|_| {
                        AiFailure::new(
                            AiFailureClass::Permanent,
                            "Could not serialize scene schema",
                        )
                    })?),
                    Some(1024),
                )
                .await
        } else {
            let client = AiClient::new(endpoint, model).map_err(|error| error.failure())?;
            client
                .complete_with_budget(
                    messages,
                    &self.api_key_for_request(),
                    Some(&schema),
                    Some(1024),
                    |_| {},
                )
                .await
                .map_err(|error| error.failure())
        };
        match &result {
            Ok(text) => {
                let diagnostic = scene_response_diagnostic(text);
                info_1(
                    &format!(
                        "[ai.scene] completed transport={transport} {diagnostic} chars={}",
                        text.chars().count()
                    )
                    .into(),
                );
            }
            Err(error) => {
                let category = format!("{:?}", error.class);
                warn_1(
                    &format!("[ai.scene] failed transport={transport} category={category}").into(),
                );
            }
        }
        result
    }

    pub fn log_scene_validation(&self, attempt: u8, raw: &str, category: &str) {
        let diagnostic = scene_response_diagnostic(raw);
        error_1(&format!(
        "[ai.scene] validation_failed attempt={attempt} category={category} {diagnostic} chars={}",
        raw.chars().count()
    ).into());
        if self.scene_json_debug_enabled() {
            match serde_json::from_str::<Value>(raw.trim()) {
                Ok(value @ Value::Object(_)) if raw.len() <= 2048 => {
                    warn_1(
                        &"[ai.scene] debug JSON follows (may contain selected vocabulary)".into(),
                    );
                    log_1(&serde_wasm_bindgen::to_value(&value).unwrap_or_default());
                }
                _ => {
                    warn_1(&"[ai.scene] debug JSON unavailable: non-JSON, reasoning, or oversized response".into());
                }
            }
        }
    }
}

fn scene_response_diagnostic(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.starts_with("<think>") {
        return format!(
            "response_shape=reasoning_prefix closed_think={} final_json_present={}",
            trimmed.contains("</think>"),
            trimmed
                .split_once("</think>")
                .is_some_and(|(_, final_text)| {
                    serde_json::from_str::<Value>(final_text.trim()).is_ok()
                }),
        );
    }
    match serde_json::from_str::<Value>(trimmed) {
        Ok(Value::Object(object)) => {
            let line_count = object
                .get("scene_lines")
                .and_then(Value::as_array)
                .map(|lines| lines.len());
            format!(
                "response_shape=json_object keys={} scene_lines_count={} unexpected_keys={}",
                object.len(),
                line_count.map_or_else(|| "missing".to_owned(), |count| count.to_string()),
                object.keys().any(|key| key != "scene_lines"),
            )
        }
        Ok(_) => "response_shape=json_non_object".to_owned(),
        Err(error) => format!(
            "response_shape=invalid_json parse_line={} parse_column={}",
            error.line(),
            error.column(),
        ),
    }
}
