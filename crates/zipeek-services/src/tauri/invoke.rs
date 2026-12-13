use js_sys::{Function, Promise, Reflect};
use serde::{Serialize, de::DeserializeOwned};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::Window;

use super::{
    TauriError,
    commands::{Command, Load},
    error::message,
};
use crate::RuntimeKind;

pub struct TauriClient {
    runtime: JsValue,
    core: JsValue,
    invoke: Function,
}

impl TauriClient {
    pub fn new(window: &Window) -> Result<Self, TauriError> {
        let runtime = Reflect::get(window.as_ref(), &JsValue::from_str("__TAURI__"))
            .map_err(|error| TauriError::JavaScript(message(error)))?;
        if !runtime.is_object() || runtime.is_null() {
            return Err(TauriError::BridgeUnavailable);
        }
        let core = Reflect::get(&runtime, &JsValue::from_str("core"))
            .map_err(|error| TauriError::JavaScript(message(error)))?;
        if !core.is_object() || core.is_null() {
            return Err(TauriError::ApiUnavailable("core"));
        }
        let invoke = Reflect::get(&core, &JsValue::from_str("invoke"))
            .map_err(|error| TauriError::JavaScript(message(error)))?
            .dyn_into::<Function>()
            .map_err(|_| TauriError::ApiUnavailable("core.invoke"))?;
        Ok(Self {
            runtime,
            core,
            invoke,
        })
    }

    pub fn is_tauri(&self) -> Result<bool, TauriError> {
        let check = Reflect::get(&self.core, &JsValue::from_str("isTauri"))
            .map_err(|error| TauriError::JavaScript(message(error)))?
            .dyn_into::<Function>()
            .map_err(|_| TauriError::ApiUnavailable("core.isTauri"))?;
        check
            .call0(&self.core)
            .map_err(|error| TauriError::JavaScript(message(error)))?
            .as_bool()
            .ok_or(TauriError::InvalidResponse("core.isTauri"))
    }

    pub fn host_platform(&self, window: &Window) -> Result<RuntimeKind, TauriError> {
        let internals = Reflect::get(
            window.as_ref(),
            &JsValue::from_str("__TAURI_OS_PLUGIN_INTERNALS__"),
        )
        .map_err(|error| TauriError::JavaScript(message(error)))?;

        if !internals.is_object() || internals.is_null() {
            return Err(TauriError::ApiUnavailable("OS plugin"));
        }
        let platform = Reflect::get(&internals, &JsValue::from_str("platform"))
            .map_err(|error| TauriError::JavaScript(message(error)))?
            .as_string()
            .ok_or(TauriError::InvalidResponse("native host platform"))?;

        Ok(RuntimeKind::from_native_platform(&platform))
    }

    pub async fn load(&self) -> Result<(), TauriError> {
        self.execute::<Load>(&()).await
    }

    pub fn runtime(&self) -> &JsValue {
        &self.runtime
    }

    pub async fn invoke_raw<A: Serialize + ?Sized>(
        &self,
        command: &'static str,
        args: &A,
    ) -> Result<JsValue, TauriError> {
        let args = serde_wasm_bindgen::to_value(args)
            .map_err(|error| TauriError::Encode(error.to_string()))?;
        let promise = self
            .invoke
            .call2(&self.core, &JsValue::from_str(command), &args)
            .map_err(|error| TauriError::rejection(command, error))?
            .dyn_into::<Promise>()
            .map_err(|_| TauriError::InvalidResponse(command))?;
        JsFuture::from(promise)
            .await
            .map_err(|error| TauriError::rejection(command, error))
    }

    pub async fn invoke<A: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        command: &'static str,
        args: &A,
    ) -> Result<T, TauriError> {
        let value = self.invoke_raw(command, args).await?;
        serde_wasm_bindgen::from_value(value).map_err(|error| TauriError::Decode(error.to_string()))
    }

    pub async fn execute<C: Command>(&self, args: &C::Args) -> Result<C::Output, TauriError> {
        self.invoke(C::NAME, args).await
    }
}
