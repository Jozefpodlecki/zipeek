use std::{cell::RefCell, future::Future, rc::Rc};

use futures::channel::oneshot;
use js_sys::{Function, Object, Promise};
use thiserror::Error;
use wasm_bindgen::{JsCast, JsValue, prelude::*};
use wasm_bindgen_futures::{JsFuture, future_to_promise, spawn_local};
use web_sys::{Document, Navigator};

use super::{JsInteropError, private_storage::PrivateStorageError};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Navigator, js_name = Navigator)]
    type LockNavigator;

    #[wasm_bindgen(method, getter, catch, js_name = locks)]
    fn locks(this: &LockNavigator) -> Result<LockManager, JsValue>;

    #[wasm_bindgen(js_name = LockManager)]
    type LockManager;

    #[wasm_bindgen(method, catch, js_name = request)]
    fn request(
        this: &LockManager,
        name: &str,
        options: &Object,
        callback: &Function,
    ) -> Result<Promise, JsValue>;
}

#[wasm_bindgen(inline_js = "export function exclusiveLockOptions(ifAvailable) { return { mode: 'exclusive', ifAvailable }; }")]
extern "C" {
    #[wasm_bindgen(js_name = exclusiveLockOptions)]
    fn exclusive_lock_options(if_available: bool) -> Object;
}

#[derive(Debug, Error)]
pub enum BrowserLockError {
    #[error("Web Locks are unavailable; a secure browser context is required")]
    Unavailable,
    #[error(transparent)]
    Storage(#[from] PrivateStorageError),
    #[error("Personal database is busy in another tab; close it and retry")]
    Busy,
    #[error("Locked operation completed without a Rust result")]
    MissingResult,
    #[error(transparent)]
    Browser(#[from] JsInteropError),
}

#[derive(Clone)]
pub struct BrowserLockService(Rc<LockManager>);

impl BrowserLockService {
    pub fn new(document: &Document) -> Result<Self, BrowserLockError> {
        let window = document.default_view().ok_or(BrowserLockError::Unavailable)?;
        if !window.is_secure_context() {
            return Err(BrowserLockError::Unavailable);
        }
        let navigator = window.navigator();
        let locks = navigator
            .unchecked_ref::<LockNavigator>()
            .locks()
            .map_err(|error| JsInteropError::new("Accessing Web Locks", error))?;
        let value: &JsValue = locks.as_ref();
        if value.is_null() || value.is_undefined() {
            return Err(BrowserLockError::Unavailable);
        }
        Ok(Self(Rc::new(locks)))
    }

    pub async fn try_exclusive<T, E, F, Fut>(
        &self,
        name: &'static str,
        operation: F,
    ) -> Result<T, E>
    where
        T: 'static,
        E: From<BrowserLockError> + 'static,
        F: FnOnce() -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        self.run_exclusive(name, true, operation).await
    }

    pub async fn exclusive<T, E, F, Fut>(
        &self,
        name: &'static str,
        operation: F,
    ) -> Result<T, E>
    where
        T: 'static,
        E: From<BrowserLockError> + 'static,
        F: FnOnce() -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        self.run_exclusive(name, false, operation).await
    }

    async fn run_exclusive<T, E, F, Fut>(
        &self,
        name: &'static str,
        if_available: bool,
        operation: F,
    ) -> Result<T, E>
    where
        T: 'static,
        E: From<BrowserLockError> + 'static,
        F: FnOnce() -> Fut + 'static,
        Fut: Future<Output = Result<T, E>> + 'static,
    {
        let mut pending = Some(operation);
        let completed = Rc::new(RefCell::new(None));
        let result_slot = completed.clone();
        let callback = Closure::<dyn FnMut(JsValue) -> Promise>::new(move |lock: JsValue| {
            if lock.is_null() || lock.is_undefined() {
                result_slot.replace(Some(Err(E::from(BrowserLockError::Busy))));
                return Promise::resolve(&JsValue::UNDEFINED);
            }
            let Some(task) = pending.take() else {
                return Promise::reject(&JsValue::from_str("Locked operation already consumed"));
            };
            let result_slot = result_slot.clone();
            future_to_promise(async move {
                result_slot.replace(Some(task().await));
                Ok(JsValue::UNDEFINED)
            })
        });
        let (sender, receiver) = oneshot::channel();
        let manager = self.0.clone();
        spawn_local(async move {
            let request = async {
                let promise = manager
                    .request(
                        name,
                        &exclusive_lock_options(if_available),
                        callback.as_ref().unchecked_ref(),
                    )
                    .map_err(|error| JsInteropError::new("Requesting Web Lock", error))?;
                JsFuture::from(promise)
                    .await
                    .map_err(|error| JsInteropError::new("Running Web Lock operation", error))?;
                Ok::<(), BrowserLockError>(())
            }
            .await;
            let result = request.map_err(E::from).and_then(|()| {
                completed
                    .borrow_mut()
                    .take()
                    .ok_or_else(|| E::from(BrowserLockError::MissingResult))?
            });
            let _ = sender.send(result);
        });
        receiver
            .await
            .map_err(|_| E::from(BrowserLockError::MissingResult))?
    }
}
