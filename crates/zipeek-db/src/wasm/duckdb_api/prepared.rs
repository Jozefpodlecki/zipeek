use js_sys::Array;
use thiserror::Error;
use wasm_bindgen::JsValue;

use super::DbConnection;
use crate::wasm::js_interop::JsInteropError;
use crate::wasm::rows::table_rows;

#[derive(Debug, Error)]
pub enum PreparedError {
    #[error("DuckDB statement preparation failed: {0}")]
    Prepare(JsInteropError),
    #[error("DuckDB statement execution failed: {0}")]
    Execute(JsInteropError),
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
    fn is_memory_trap(&self) -> bool {
        match self {
            Self::Prepare(error) | Self::Execute(error) | Self::Cleanup(error) => error.is_memory_trap(),
            Self::Decode(_) => false,
            Self::ExecuteAndCleanup { execution, cleanup } => execution.is_memory_trap() || cleanup.is_memory_trap(),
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
            let error = PreparedError::Prepare(JsInteropError::new("Preparing DuckDB statement", error));
            if error.is_memory_trap() {
                self.state.set(super::ConnectionState::Unusable);
            }
            error
        })?;
        let queried = statement
            .query_parameters(parameters)
            .await
            .map_err(|error| PreparedError::Execute(JsInteropError::new(operation, error)))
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
        PreparedError::Execute(JsInteropError::new("statement", JsValue::from_str(message)))
    }

    #[test]
    fn preserves_execution_and_cleanup_causes() {
        let error =
            resolve_query_and_close::<()>(Err(error("query failed")), Err(error("close failed")))
                .unwrap_err();
        assert!(matches!(error, PreparedError::ExecuteAndCleanup { .. }));
        assert!(error.to_string().contains("query failed"));
        assert!(error.to_string().contains("close failed"));
    }
}
