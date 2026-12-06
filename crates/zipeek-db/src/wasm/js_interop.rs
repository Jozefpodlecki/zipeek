use js_sys::Reflect;
use thiserror::Error;
use wasm_bindgen::JsValue;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
#[error("{operation}: {message}")]
pub struct JsInteropError {
    operation: &'static str,
    message: String,
}

impl JsInteropError {
    pub fn new(operation: &'static str, value: JsValue) -> Self {
        let message = Reflect::get(&value, &"message".into())
            .ok()
            .and_then(|message| message.as_string())
            .or_else(|| value.as_string())
            .unwrap_or_else(|| format!("{value:?}"));
        Self { operation, message }
    }

    pub fn operation(&self) -> &'static str {
        self.operation
    }

    pub(super) fn is_memory_trap(&self) -> bool {
        self.message
            .to_ascii_lowercase()
            .contains("memory access out of bounds")
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}
