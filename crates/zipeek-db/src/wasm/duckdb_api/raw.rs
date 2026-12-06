use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use wasm_bindgen_futures::JsFuture;

use crate::load_module;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(typescript_type = "DuckDBModule")]
    pub type DuckDbModule;

    #[wasm_bindgen(typescript_type = "AsyncDuckDB")]
    pub type RawAsyncDuckDb;

    #[wasm_bindgen(typescript_type = "VoidLogger")]
    pub type VoidLogger;

    #[wasm_bindgen(typescript_type = "AsyncDuckDBConnection")]
    pub type RawDuckDbConnection;

    #[wasm_bindgen(typescript_type = "AsyncPreparedStatement")]
    pub type DuckDbPreparedStatement;

    #[wasm_bindgen(method, catch, js_name = selectBundle)]
    pub async fn select_bundle(
        this: &DuckDbModule,
        candidates: &JsValue,
    ) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(method, catch, js_name = instantiate)]
    pub async fn instantiate(this: &RawAsyncDuckDb, module_url: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = registerFileBuffer)]
    pub async fn register_file_buffer(
        this: &RawAsyncDuckDb,
        filename: &str,
        bytes: &Uint8Array,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = open)]
    pub async fn open(this: &RawAsyncDuckDb, options: &JsValue) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = connect)]
    pub async fn connect(this: &RawAsyncDuckDb) -> Result<RawDuckDbConnection, JsValue>;

    #[wasm_bindgen(method, catch, js_name = flushFiles)]
    pub async fn flush_files(this: &RawAsyncDuckDb) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = dropFile)]
    pub async fn drop_file(this: &RawAsyncDuckDb, filename: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = detach)]
    pub fn detach(this: &RawAsyncDuckDb) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = prepare)]
    pub async fn prepare(
        this: &RawDuckDbConnection,
        sql: &str,
    ) -> Result<DuckDbPreparedStatement, JsValue>;

    #[wasm_bindgen(method, catch, js_name = query)]
    pub async fn query(this: &RawDuckDbConnection, sql: &str) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(method, catch, js_name = insertArrowFromIPCStream)]
    pub async fn insert_arrow_ipc(
        this: &RawDuckDbConnection,
        bytes: &Uint8Array,
        options: &JsValue,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = close)]
    pub async fn close_connection(this: &RawDuckDbConnection) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = close)]
    pub async fn close_statement(this: &DuckDbPreparedStatement) -> Result<(), JsValue>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessMode {
    ReadOnly,
    ReadWrite,
}

impl AccessMode {
    fn javascript_name(self) -> &'static str {
        match self {
            Self::ReadOnly => "READ_ONLY",
            Self::ReadWrite => "READ_WRITE",
        }
    }
}

fn construct(module: &JsValue, constructor: &str, args: &Array) -> Result<JsValue, JsValue> {
    let class = Reflect::get(module, &JsValue::from_str(constructor))?
        .dyn_into::<Function>()
        .map_err(|_| JsValue::from_str("DuckDB constructor is not callable"))?;
    Reflect::construct(&class, args)
}

impl DuckDbModule {
    pub async fn load(url: &str) -> Result<Self, JsValue> {
        Ok(load_module(url).await?.unchecked_into())
    }

    pub fn open_options(&self, path: &str, mode: AccessMode) -> Result<JsValue, JsValue> {
        let access_modes = Reflect::get(self.as_ref(), &JsValue::from_str("DuckDBAccessMode"))?;
        let access_mode = Reflect::get(&access_modes, &JsValue::from_str(mode.javascript_name()))?;
        if access_mode.is_undefined() {
            return Err(JsValue::from_str("DuckDB access mode is unavailable"));
        }
        let options = Object::new();
        Reflect::set(
            &options,
            &JsValue::from_str("path"),
            &JsValue::from_str(path),
        )?;
        Reflect::set(&options, &JsValue::from_str("accessMode"), &access_mode)?;
        Ok(options.into())
    }

    pub fn void_logger(&self) -> Result<VoidLogger, JsValue> {
        Ok(construct(self.as_ref(), "VoidLogger", &Array::new())?.unchecked_into())
    }

    pub fn async_duck_db(
        &self,
        logger: &VoidLogger,
        worker: &JsValue,
    ) -> Result<RawAsyncDuckDb, JsValue> {
        let args = Array::new();
        args.push(logger.as_ref());
        args.push(worker);
        Ok(construct(self.as_ref(), "AsyncDuckDB", &args)?.unchecked_into())
    }
}

impl DuckDbPreparedStatement {
    pub async fn query_parameters(&self, parameters: &Array) -> Result<JsValue, JsValue> {
        let query = Reflect::get(self.as_ref(), &JsValue::from_str("query"))?
            .dyn_into::<Function>()
            .map_err(|_| JsValue::from_str("Prepared statement query method is not callable"))?;
        let result = query.apply(self.as_ref(), parameters)?;
        let promise = result.dyn_into::<Promise>()?;
        JsFuture::from(promise).await
    }
}
