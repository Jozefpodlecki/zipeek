use std::{cell::RefCell, future::Future, rc::Rc};
use js_sys::{Object, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue, prelude::*};
use wasm_bindgen_futures::future_to_promise;

use super::super::error::js_error;
use super::super::DbError;

const HISTORY_LOCK: &str = "zipeek-personal-learning-v1";

#[derive(Clone, Default)]
pub(super) struct HistoryLock;

impl HistoryLock {
    pub(super) fn new() -> Self {
        Self
    }

    pub(super) async fn run<T, F, Fut>(
        &self,
        operation_name: &'static str,
        operation: F,
    ) -> Result<T, DbError>
    where
        T: 'static,
        F: FnOnce() -> Fut + 'static,
        Fut: Future<Output = Result<T, DbError>> + 'static,
    {
        let pending = Rc::new(RefCell::new(Some(operation)));
        let completed = Rc::new(RefCell::new(None));
        let result_slot = completed.clone();
        let callback = Closure::<dyn FnMut() -> Promise>::new(move || {
            let Some(task) = pending.borrow_mut().take() else {
                return Promise::reject(&JsValue::from_str("History operation already consumed"));
            };
            let result_slot = result_slot.clone();
            future_to_promise(async move {
                let result = task().await;
                result_slot.replace(Some(result));
                Ok(JsValue::UNDEFINED)
            })
        });
        with_history_lock(callback.as_ref().unchecked_ref())
            .await
            .map_err(|error| js_error(operation_name, error))?;
        let result = completed.borrow_mut().take();
        result.ok_or_else(|| DbError::Decode(
            "History operation completed without a Rust result".into(),
        ))?
    }

}

pub(super) async fn with_history_lock(callback: &js_sys::Function) -> Result<JsValue, JsValue> {
    use super::super::browser_api::{args, call, method, property};

    let global = js_sys::global();
    let secure = property(&global, "isSecureContext")?.as_bool() == Some(true);
    let navigator = property(&global, "navigator")?;
    let storage = property(&navigator, "storage")?;
    if !secure || method(&storage, "getDirectory").is_err() {
        return Err(JsValue::from_str(
            "Learning history requires HTTPS/localhost and OPFS",
        ));
    }
    let locks = property(&navigator, "locks")?;
    if method(&locks, "request").is_err() {
        return Err(JsValue::from_str(
            "Learning history requires the Web Locks API",
        ));
    }
    let options = Object::new();
    Reflect::set(
        &options,
        &JsValue::from_str("mode"),
        &JsValue::from_str("exclusive"),
    )?;
    Reflect::set(&options, &JsValue::from_str("ifAvailable"), &JsValue::TRUE)?;
    let task = callback.clone();
    let locked = Closure::<dyn FnMut(JsValue) -> Promise>::new(move |lock: JsValue| {
        if lock.is_null() || lock.is_undefined() {
            return Promise::reject(&JsValue::from_str(
                "Learning history is busy in another tab; retry after closing it",
            ));
        }
        match task.call0(&JsValue::UNDEFINED) {
            Ok(value) => Promise::resolve(&value),
            Err(error) => Promise::reject(&error),
        }
    });
    let requested = call(
        &locks,
        "request",
        &args(&[
            JsValue::from_str(HISTORY_LOCK),
            options.into(),
            locked.as_ref().clone(),
        ]),
    )?
    .dyn_into::<Promise>()
    .map_err(|_| JsValue::from_str("Web Locks request did not return a promise"))?;
    wasm_bindgen_futures::JsFuture::from(requested).await
}

