//! Correctable tool-request failures are distinct from transport or handler failures.
use serde_json::{Value, json};

#[derive(Debug)]
pub enum ToolRejection {
    InvalidArguments(String),
    RepeatedLookup,
    ResultTooLarge { actual: usize, limit: usize },
}

impl ToolRejection {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidArguments(_) => "invalid_arguments",
            Self::RepeatedLookup => "repeated_lookup",
            Self::ResultTooLarge { .. } => "result_too_large",
        }
    }

    pub fn message(&self) -> String {
        match self {
            Self::InvalidArguments(message) => message.clone(),
            Self::RepeatedLookup => "Identical lookup already requested; use its earlier result or change the arguments.".into(),
            Self::ResultTooLarge { actual, limit } => format!(
                "Lookup returned {actual} bytes (limit {limit}); narrow the query or reduce the page size."
            ),
        }
    }

    pub fn to_result(&self) -> Value {
        json!({"tool_error":{"code":self.code(),"message":self.message()}})
    }

    /// The top-level `tool_error` property is reserved for rejected calls.
    pub fn is_result(value: &Value) -> bool {
        value.get("tool_error").is_some()
    }
}

pub enum ToolOutcome {
    Success(Value),
    Rejected(ToolRejection),
}
