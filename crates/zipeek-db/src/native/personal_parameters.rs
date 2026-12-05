use super::QueryParameter;
use serde_json::Value;

/// Bind scalar data rather than constructing SQL from learner-owned strings.
pub(super) fn owned_parameters(values: &[Value]) -> Option<Vec<Box<dyn QueryParameter>>> {
    values
        .iter()
        .map(|value| {
            let parameter: Box<dyn QueryParameter> = match value {
                Value::Null => Box::new(None::<String>),
                Value::Bool(value) => Box::new(*value),
                Value::String(value) => Box::new(value.clone()),
                Value::Number(value) => match value.as_i64() {
                    Some(integer) => Box::new(integer),
                    None => Box::new(value.as_f64()?),
                },
                _ => return None,
            };
            Some(parameter)
        })
        .collect()
}
