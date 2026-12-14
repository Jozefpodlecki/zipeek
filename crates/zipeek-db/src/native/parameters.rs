use super::{Parameters, QueryParameter};
use serde_json::Value;

#[derive(Clone, Copy)]
pub struct QueryParameters<'a>(&'a [&'a dyn QueryParameter]);

impl<'a> QueryParameters<'a> {
    pub const EMPTY: Self = Self(&[]);

    pub const fn new(values: &'a [&'a dyn QueryParameter]) -> Self {
        Self(values)
    }

    pub fn is_empty(self) -> bool {
        self.0.is_empty()
    }

    pub fn into_driver(self) -> Parameters<'a> {
        Parameters::Positional(self.0)
    }
}

pub fn owned_parameters(values: &[Value]) -> Result<Vec<Box<dyn QueryParameter>>, String> {
    values
        .iter()
        .map(|value| {
            let parameter: Box<dyn QueryParameter> = match value {
                Value::Null => Box::new(None::<String>),
                Value::Bool(value) => Box::new(*value),
                Value::String(value) => Box::new(value.clone()),
                Value::Number(value) => {
                    if let Some(integer) = value.as_i64() {
                        Box::new(integer)
                    } else if let Some(integer) = value.as_u64() {
                        Box::new(integer)
                    } else {
                        Box::new(
                            value
                                .as_f64()
                                .ok_or("Invalid numeric query parameter")?,
                        )
                    }
                }
                _ => return Err("Query parameter must be a scalar".into()),
            };
            Ok(parameter)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Parameters, QueryParameter, QueryParameters, owned_parameters};
    use serde_json::{Value, json};

    #[test]
    fn scalar_conversion_rejects_composites() {
        assert!(owned_parameters(&[json!([1])]).is_err());
        assert!(owned_parameters(&[json!({"value": 1})]).is_err());
        assert!(owned_parameters(&[Value::Null, json!(true), json!("text"), json!(-1), json!(u64::MAX), json!(1.5)]).is_ok());
    }

    #[test]
    fn empty_and_bound_parameters_preserve_positional_representation() {
        assert!(QueryParameters::EMPTY.is_empty());
        let id = 7_i32;
        let name = "word";
        let values: [&dyn QueryParameter; 2] = [&id, &name];
        let parameters = QueryParameters::new(&values);
        assert!(!parameters.is_empty());
        assert!(matches!(parameters.into_driver(), Parameters::Positional(values) if values.len() == 2));
        assert!(matches!(QueryParameters::EMPTY.into_driver(), Parameters::Positional(values) if values.is_empty()));
    }
}
