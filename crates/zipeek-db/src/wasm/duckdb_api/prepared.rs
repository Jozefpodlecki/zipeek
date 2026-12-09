use std::fmt;

use js_sys::{Array, JSON};
use thiserror::Error;
use wasm_bindgen::JsValue;

use super::DbConnection;
use zipeek_browser::js_interop::JsInteropError;
use crate::wasm::{is_memory_trap, rows::table_rows};

#[derive(Debug, Error)]
pub enum PreparedError {
    #[error("DuckDB statement preparation failed: {0}")]
    Prepare(JsInteropError),
    #[error(
        "DuckDB statement execution failed: {source}; parameter JSON UTF-8 bytes: {parameter_json_bytes}"
    )]
    Execute {
        source: JsInteropError,
        parameter_json_bytes: ParameterJsonSize,
    },
    #[error("DuckDB result conversion failed: {0}")]
    Decode(JsInteropError),
    #[error("DuckDB statement cleanup failed: {0}")]
    Cleanup(JsInteropError),
    #[error("DuckDB statement execution failed: {execution}; cleanup also failed: {cleanup}")]
    ExecuteAndCleanup {
        execution: Box<PreparedError>,
        cleanup: Box<PreparedError>,
    },
}

impl PreparedError {
    pub fn is_memory_trap(&self) -> bool {
        match self {
            Self::Prepare(error) | Self::Cleanup(error) => is_memory_trap(error),
            Self::Execute { source, .. } => is_memory_trap(source),
            Self::Decode(_) => false,
            Self::ExecuteAndCleanup { execution, cleanup } => {
                execution.is_memory_trap() || cleanup.is_memory_trap()
            }
        }
    }
}

fn serialized_parameter_bytes(parameters: &Array) -> Result<usize, JsValue> {
    JSON::stringify(parameters.as_ref())?
        .as_string()
        .map(|serialized| serialized.len())
        .ok_or_else(|| JsValue::from_str("Prepared parameter JSON is not a string"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParameterJsonSize(Option<usize>);

impl ParameterJsonSize {
    fn measure(parameters: &Array) -> Self {
        Self(serialized_parameter_bytes(parameters).ok())
    }
}

impl fmt::Display for ParameterJsonSize {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(bytes) => write!(formatter, "{bytes}"),
            None => formatter.write_str("unavailable"),
        }
    }
}

impl DbConnection {
    pub async fn execute_prepared(
        &self,
        sql: &str,
        parameters: &Array,
        operation: &'static str,
    ) -> Result<JsValue, PreparedError> {
        let statement = self.prepare(sql).await.map_err(|error| {
            let error =
                PreparedError::Prepare(JsInteropError::new("Preparing DuckDB statement", error));
            if error.is_memory_trap() {
                self.state.set(super::ConnectionState::Unusable);
            }
            error
        })?;
        if log::log_enabled!(log::Level::Trace) {
            log::trace!(
                "DuckDB prepared execution: {operation}; parameter_count={}; serialized_parameter_json_utf8_bytes={}",
                parameters.length(),
                ParameterJsonSize::measure(parameters),
            );
        }
        let queried = statement
            .query_parameters(parameters)
            .await
            .map_err(|error| PreparedError::Execute {
                source: JsInteropError::new(operation, error),
                parameter_json_bytes: ParameterJsonSize::measure(parameters),
            })
            .and_then(|table| {
                table_rows(&table).map_err(|error| {
                    PreparedError::Decode(JsInteropError::new(
                        "Converting DuckDB query rows",
                        error,
                    ))
                })
            });
        if queried.as_ref().is_err_and(PreparedError::is_memory_trap) {
            self.state.set(super::ConnectionState::Unusable);
            return queried;
        }
        let closed = statement.close_statement().await.map_err(|error| {
            PreparedError::Cleanup(JsInteropError::new("Closing DuckDB statement", error))
        });
        if closed.as_ref().is_err_and(PreparedError::is_memory_trap) {
            self.state.set(super::ConnectionState::Unusable);
        }
        resolve_query_and_close(queried, closed)
    }
}

fn resolve_query_and_close<T>(
    query: Result<T, PreparedError>,
    close: Result<(), PreparedError>,
) -> Result<T, PreparedError> {
    match (query, close) {
        (Ok(rows), Ok(())) => Ok(rows),
        (Err(query), Ok(())) => Err(query),
        (Ok(_), Err(close)) => Err(close),
        (Err(execution), Err(cleanup)) => Err(PreparedError::ExecuteAndCleanup {
            execution: Box::new(execution),
            cleanup: Box::new(cleanup),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(message: &'static str) -> PreparedError {
        PreparedError::Execute {
            source: JsInteropError::new("statement", JsValue::from_str(message)),
            parameter_json_bytes: ParameterJsonSize(Some(16)),
        }
    }

    #[test]
    fn parameter_size_counts_utf8_and_json_escaping() {
        let parameters = Array::new();
        parameters.push(&JsValue::from_str("猫\n\""));
        parameters.push(&JsValue::NULL);
        assert_eq!(serialized_parameter_bytes(&parameters).unwrap(), 16);
    }

    #[test]
    fn preserves_execution_and_cleanup_causes() {
        let error =
            resolve_query_and_close::<()>(Err(error("query failed")), Err(error("close failed")))
                .unwrap_err();
        assert!(matches!(error, PreparedError::ExecuteAndCleanup { .. }));
        assert!(error.to_string().contains("query failed"));
        assert!(error.to_string().contains("parameter JSON UTF-8 bytes: 16"));
        assert!(error.to_string().contains("close failed"));
    }
}
