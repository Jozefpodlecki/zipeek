use super::AiRuntime;

impl AiRuntime {
    pub(crate) async fn complete_scene<M: serde::Serialize>(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<M>,
    ) -> Result<String, String> {
        if model.trim().is_empty() {
            return Err("Choose an AI model in Settings before generating exercises".to_owned());
        }
        let messages = messages
            .into_iter()
            .map(serde_json::to_value)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| "Could not serialize image scene messages".to_owned())?;
        let schema = zipeek_ai_client::ResponseFormat::strict_schema(
            "image_scene",
            zipeek_ai_protocol::image_scene::json_schema(),
        );
        let native = self.capability.enabled();
        let transport = if native { "desktop" } else { "browser_sse" };
        web_sys::console::info_1(&format!(
        "[ai.scene] start transport={transport} schema=image_scene strict=true output_budget=1024"
    ).into());
        let result = if native {
            self.capability
                .complete(
                    endpoint,
                    model,
                    messages,
                    &self.api_key_for_request(),
                    Some(
                        serde_json::to_value(&schema)
                            .map_err(|_| "Could not serialize scene schema".to_owned())?,
                    ),
                    Some(1024),
                )
                .await
                .map_err(|error| error.to_string())
        } else {
            let client = zipeek_ai_client::AiClient::new(endpoint, model)
                .map_err(|error| error.to_string())?;
            client
                .complete_with_budget(
                    messages,
                    &self.api_key_for_request(),
                    Some(&schema),
                    Some(1024),
                    |_| {},
                )
                .await
                .map_err(|error| error.to_string())
        };
        match &result {
            Ok(text) => {
                let diagnostic = scene_response_diagnostic(text);
                web_sys::console::info_1(
                    &format!(
                        "[ai.scene] completed transport={transport} {diagnostic} chars={}",
                        text.chars().count()
                    )
                    .into(),
                );
            }
            Err(error) => {
                let category = if scene_schema_rejected(error) {
                    "schema_rejected"
                } else if error.contains("model_mismatch") || error.contains("model unavailable") {
                    "model_mismatch"
                } else if error.contains("HTTP 400") || error.contains("HTTP 422") {
                    "invalid_request"
                } else if error.contains("token limit") || error.contains("output limit") {
                    "output_limit"
                } else if error.contains("timed out") {
                    "timeout"
                } else {
                    "provider_error"
                };
                web_sys::console::warn_1(
                    &format!("[ai.scene] failed transport={transport} category={category}").into(),
                );
            }
        }
        match result {
            Err(error) if scene_schema_rejected(&error) => Err(format!(
                "The AI provider rejected the strict image-scene JSON schema. No unconstrained fallback was attempted. {error}"
            )),
            other => other,
        }
    }

    pub(crate) fn log_scene_validation(&self, attempt: u8, raw: &str, category: &str) {
        let diagnostic = scene_response_diagnostic(raw);
        web_sys::console::error_1(&format!(
        "[ai.scene] validation_failed attempt={attempt} category={category} {diagnostic} chars={}",
        raw.chars().count()
    ).into());
        if self.scene_json_debug_enabled() {
            match serde_json::from_str::<serde_json::Value>(raw.trim()) {
                Ok(value @ serde_json::Value::Object(_)) if raw.len() <= 2048 => {
                    web_sys::console::warn_1(
                        &"[ai.scene] debug JSON follows (may contain selected vocabulary)".into(),
                    );
                    web_sys::console::log_1(
                        &serde_wasm_bindgen::to_value(&value).unwrap_or_default(),
                    );
                }
                _ => {
                    web_sys::console::warn_1(&"[ai.scene] debug JSON unavailable: non-JSON, reasoning, or oversized response".into());
                }
            }
        }
    }
}

fn scene_schema_rejected(error: &str) -> bool {
    error.contains("schema_rejected")
        || error.contains("response_format")
        || error.contains("json_schema")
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
                    serde_json::from_str::<serde_json::Value>(final_text.trim()).is_ok()
                }),
        );
    }
    match serde_json::from_str::<serde_json::Value>(trimmed) {
        Ok(serde_json::Value::Object(object)) => {
            let line_count = object
                .get("scene_lines")
                .and_then(serde_json::Value::as_array)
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

#[cfg(test)]
mod scene_diagnostic_tests {

    #[test]
    fn scene_http_400_does_not_imply_schema_rejection() {
        assert!(!super::scene_schema_rejected(
            "AI request rejected (HTTP 400): model_mismatch"
        ));
        assert!(!super::scene_schema_rejected(
            "AI request rejected (HTTP 422): invalid_request"
        ));
        assert!(super::scene_schema_rejected(
            "AI request rejected (HTTP 400): schema_rejected"
        ));
    }

    use super::scene_response_diagnostic;

    #[test]
    fn reports_json_contract_shape_without_serializing_values() {
        let summary = scene_response_diagnostic(r#"{"scene_lines":["Sensitive scene text"]}"#);
        assert!(summary.contains("response_shape=json_object"));
        assert!(summary.contains("scene_lines_count=1"));
        assert!(!summary.contains("Sensitive"));
        let summary = scene_response_diagnostic(r#"{"unexpected":"Sensitive scene text"}"#);
        assert!(summary.contains("scene_lines_count=missing"));
        assert!(summary.contains("unexpected_keys=true"));
        assert!(!summary.contains("Sensitive"));
    }

    #[test]
    fn reports_incomplete_reasoning_without_logging_it() {
        let summary = scene_response_diagnostic("<think>private reasoning");
        assert!(summary.contains("closed_think=false"));
        assert!(!summary.contains("private reasoning"));
    }
}
