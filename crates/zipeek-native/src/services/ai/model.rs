use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub(super) struct ChatRequest {
    model: String,
    messages: Vec<Value>,
    temperature: f32,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_completion_tokens: Option<u32>,
}

impl ChatRequest {
    pub fn new(
        model: String,
        messages: Vec<Value>,
        response_format: Option<Value>,
        max_completion_tokens: Option<u32>,
    ) -> Self {
        Self {
            model,
            messages,
            temperature: 0.2,
            stream: false,
            response_format,
            max_completion_tokens,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_contract_omits_unused_options() {
        let request = ChatRequest::new(
            "model".into(),
            vec![serde_json::json!({"role":"user","content":"hello"})],
            None,
            None,
        );
        let value = serde_json::to_value(request).unwrap();
        assert!(value.get("response_format").is_none());
        assert!(value.get("max_completion_tokens").is_none());
        assert!((value["temperature"].as_f64().unwrap() - 0.2).abs() < 1e-7);
        assert_eq!(value["stream"], false);
    }
}
