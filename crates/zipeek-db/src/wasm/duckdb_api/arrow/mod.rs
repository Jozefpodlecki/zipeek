use js_sys::{Object, Reflect, Uint8Array};
use wasm_bindgen::JsValue;

use super::{ConnectionState, DbConnection};
use crate::learning::arrow::{Layout, MAX_IPC_BYTES};
use crate::wasm::{DbError, error::js_error, is_memory_trap};
use zipeek_browser::js_interop::JsInteropError;

impl DbConnection {
    /// Caller owns the transaction. Never fall back in the same transaction after
    /// worker mutation; the repository verifies durable markers before retrying.
    pub async fn insert_learning_arrow(
        &self,
        layout: Layout,
        ipc: &Uint8Array,
    ) -> Result<(), DbError> {
        self.ensure_usable()
            .map_err(|error| js_error("Checking Arrow connection", error))?;
        if self.state.get() != ConnectionState::Active {
            return Err(DbError::Decode(
                "Arrow import requires an active transaction".into(),
            ));
        }
        if ipc.length() == 0 || ipc.length() as usize > MAX_IPC_BYTES {
            return Err(DbError::Decode("Arrow IPC exceeds transfer bounds".into()));
        }
        self.query(&layout.create_stage())
            .await
            .map_err(|error| js_error("Creating Arrow learning stage", error))?;
        let options = Object::new();
        Reflect::set(&options, &"name".into(), &"zipeek_arrow_stage".into())
            .map_err(|error| js_error("Configuring Arrow learning stage", error))?;
        Reflect::set(&options, &"create".into(), &JsValue::FALSE)
            .map_err(|error| js_error("Configuring Arrow learning stage", error))?;
        self.raw
            .insert_arrow_ipc(ipc, options.as_ref())
            .await
            .map_err(|error| {
                let error = JsInteropError::new("Importing learning Arrow IPC", error);
                if is_memory_trap(&error) {
                    self.state.set(ConnectionState::Unusable);
                }
                DbError::from(error)
            })?;
        self.query(&layout.merge_stage())
            .await
            .map_err(|error| js_error("Merging Arrow learning stage", error))?;
        self.query("DROP TABLE zipeek_arrow_stage")
            .await
            .map_err(|error| js_error("Dropping Arrow learning stage", error))?;
        Ok(())
    }
}
