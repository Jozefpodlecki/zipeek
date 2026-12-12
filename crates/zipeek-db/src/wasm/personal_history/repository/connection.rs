use super::super::PersonalHistoryError;
use crate::learning::schema;
use crate::wasm::{DbError, duckdb_api::DbConnection, error::js_error};
use js_sys::Array;
use serde::de::DeserializeOwned;
use serde_json::Value;
use wasm_bindgen::JsValue;

pub(super) fn parameters(values: &[Value]) -> Result<Array, DbError> {
    let result = Array::new();
    for value in values {
        let parameter = if value.is_null() {
            JsValue::NULL
        } else {
            serde_wasm_bindgen::to_value(value).map_err(PersonalHistoryError::Serialization)?
        };
        result.push(&parameter);
    }
    Ok(result)
}

pub(super) fn decode_rows<T: DeserializeOwned>(rows: JsValue) -> Result<T, DbError> {
    serde_wasm_bindgen::from_value(rows)
        .map_err(|error| PersonalHistoryError::Serialization(error).into())
}

pub(super) async fn initialize(connection: &DbConnection) -> Result<(), DbError> {
    connection
        .query(schema::INITIALIZE)
        .await
        .map_err(|error| js_error("Initializing learning schema", error))?;
    Ok(())
}

pub(super) async fn checkpoint(
    connection: &DbConnection,
    operation: &'static str,
) -> Result<(), DbError> {
    connection
        .query("CHECKPOINT")
        .await
        .map_err(|error| js_error(operation, error))?;
    Ok(())
}
