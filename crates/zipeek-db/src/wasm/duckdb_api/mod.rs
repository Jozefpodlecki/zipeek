use zipeek_browser::js_interop::JsInteropError;
mod arrow;
mod prepared;
mod raw;
mod transaction;

use std::cell::Cell;

use js_sys::Uint8Array;
use wasm_bindgen::JsValue;

use super::DbError;

pub use prepared::{ParameterJsonSize, PreparedError};
pub use raw::{AccessMode, DuckDbModule, DuckDbPreparedStatement};
pub use transaction::{DbTransaction, TransactionError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConnectionState {
    Ready,
    Active,
    Unusable,
}

pub struct DuckDb(raw::RawAsyncDuckDb);

impl DuckDb {
    pub(super) fn from_raw(raw: raw::RawAsyncDuckDb) -> Self {
        Self(raw)
    }

    pub async fn instantiate(&self, module_url: &str) -> Result<(), JsValue> {
        self.0.instantiate(module_url).await
    }

    pub async fn register_file_buffer(
        &self,
        filename: &str,
        bytes: &Uint8Array,
    ) -> Result<(), JsValue> {
        self.0.register_file_buffer(filename, bytes).await
    }

    pub async fn open(&self, options: &JsValue) -> Result<(), JsValue> {
        self.0.open(options).await
    }

    pub async fn connect(&self) -> Result<DbConnection, JsValue> {
        self.0.connect().await.map(DbConnection::new)
    }

    pub async fn flush_files(&self) -> Result<(), JsValue> {
        self.0.flush_files().await
    }

    pub async fn drop_file(&self, filename: &str) -> Result<(), JsValue> {
        self.0.drop_file(filename).await
    }
}

impl Drop for DuckDb {
    fn drop(&mut self) {
        if let Err(error) = self.0.detach() {
            log::warn!("Detaching DuckDB worker listeners failed: {error:?}");
        }
    }
}

pub struct DbConnection {
    raw: raw::RawDuckDbConnection,
    state: Cell<ConnectionState>,
}

impl DbConnection {
    fn new(raw: raw::RawDuckDbConnection) -> Self {
        Self {
            raw,
            state: Cell::new(ConnectionState::Ready),
        }
    }

    pub(super) fn is_unusable(&self) -> bool {
        self.state.get() == ConnectionState::Unusable
    }

    fn ensure_usable(&self) -> Result<(), JsValue> {
        if self.state.get() == ConnectionState::Unusable {
            Err(JsValue::from_str(
                "DuckDB connection has an unfinished transaction and must be closed",
            ))
        } else {
            Ok(())
        }
    }

    pub async fn query(&self, sql: &str) -> Result<JsValue, JsValue> {
        self.ensure_usable()?;
        let result = self.raw.query(sql).await;
        if let Err(error) = &result {
            if super::is_memory_trap(&JsInteropError::new(
                "Executing DuckDB query",
                error.clone(),
            )) {
                self.state.set(ConnectionState::Unusable);
            }
        }
        result
    }

    pub async fn prepare(&self, sql: &str) -> Result<DuckDbPreparedStatement, JsValue> {
        self.ensure_usable()?;
        self.raw.prepare(sql).await
    }

    pub async fn close_connection(&self) -> Result<(), JsValue> {
        self.raw.close_connection().await
    }

    pub async fn begin_transaction(&mut self) -> Result<DbTransaction<'_>, DbError> {
        transaction::begin(self).await
    }
}
