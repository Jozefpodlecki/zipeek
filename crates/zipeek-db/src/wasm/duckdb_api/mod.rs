mod prepared;
mod raw;
mod transaction;

use std::cell::Cell;

use js_sys::Uint8Array;
use wasm_bindgen::{JsCast, JsValue};

use super::DbError;

pub use prepared::PreparedError;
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

    pub(super) fn duplicate_for_cleanup(&self) -> Self {
        let value: &JsValue = self.0.as_ref();
        Self(value.clone().unchecked_into())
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

    pub async fn terminate(&self) -> Result<(), JsValue> {
        self.0.terminate().await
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

    pub(super) fn duplicate_for_cleanup(&self) -> Self {
        let value: &JsValue = self.raw.as_ref();
        Self::new(value.clone().unchecked_into())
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
            if super::js_interop::JsInteropError::new("Executing DuckDB query", error.clone())
                .is_memory_trap()
            {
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
