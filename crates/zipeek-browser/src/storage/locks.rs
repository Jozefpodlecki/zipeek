use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;
use std::{cell::RefCell, future::Future, rc::Rc};

use futures::channel::oneshot;
use js_sys::{Array, Function, Object, Promise};
use thiserror::Error;
use wasm_bindgen::{JsCast, JsValue, prelude::*};
use wasm_bindgen_futures::{JsFuture, future_to_promise, spawn_local};
use web_sys::{EventTarget, Navigator};

use super::opfs::PrivateStorageError;
use crate::js_interop::JsInteropError;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Navigator, js_name = Navigator)]
    type LockNavigator;

    #[wasm_bindgen(method, getter, catch, js_name = locks)]
    fn locks(this: &LockNavigator) -> Result<LockManager, JsValue>;

    #[wasm_bindgen(js_name = LockManager)]
    pub type LockManager;

    #[wasm_bindgen(method, catch, js_name = query)]
    fn query(this: &LockManager) -> Result<Promise, JsValue>;

    #[wasm_bindgen(js_name = Object)]
    type LockSnapshotResponse;

    #[wasm_bindgen(method, getter, catch, js_name = held)]
    fn held(this: &LockSnapshotResponse) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_name = Object)]
    type LockInfoResponse;

    #[wasm_bindgen(method, getter, catch, js_name = name)]
    fn name(this: &LockInfoResponse) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(method, catch, js_name = request)]
    fn request(
        this: &LockManager,
        name: &str,
        options: &Object,
        callback: &Function,
    ) -> Result<Promise, JsValue>;
}

#[wasm_bindgen(inline_js = r#"
export function exclusiveLockOptions(ifAvailable) {
    return { mode: 'exclusive', ifAvailable };
}

export function holdSharedUntilPagehide(manager, name, target) {
    return new Promise((ready, reject) => {
        let ended = false;
        let release;
        const pagehide = () => {
            ended = true;
            if (release) release();
        };
        target.addEventListener('pagehide', pagehide, { once: true });
        manager.request(name, { mode: 'shared' }, () => {
            if (ended) {
                reject(new Error('Document closed before storage session acquisition'));
                return;
            }
            ready();
            return new Promise(resolve => {
                release = resolve;
            });
        }).then(
            () => target.removeEventListener('pagehide', pagehide),
            error => {
                target.removeEventListener('pagehide', pagehide);
                reject(error);
            },
        );
    });
}
"#)]
extern "C" {
    #[wasm_bindgen(js_name = exclusiveLockOptions)]
    fn exclusive_lock_options(if_available: bool) -> Object;

    #[wasm_bindgen(catch, js_name = holdSharedUntilPagehide)]
    fn hold_shared_until_pagehide(
        manager: &LockManager,
        name: &str,
        target: &EventTarget,
    ) -> Result<Promise, JsValue>;
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum BrowserLockError {
    #[error("Web Locks are unavailable; a secure browser context is required")]
    Unavailable,
    #[error(transparent)]
    Storage(#[from] PrivateStorageError),
    #[error("Storage is busy with another operation; retry after it finishes")]
    Busy,
    #[error("Locked operation completed without a Rust result")]
    MissingResult,
    #[error("Unexpected browser response while reading {0}")]
    InvalidSnapshot(&'static str),
    #[error(transparent)]
    Browser(#[from] JsInteropError),
}

#[derive(Clone)]
pub struct BrowserLockService(Rc<LockManager>);

impl Debug for BrowserLockService {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter
            .debug_struct("BrowserLockService")
            .finish_non_exhaustive()
    }
}

impl PartialEq for BrowserLockService {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl LockManager {
    pub fn from_navigator(navigator: &Navigator) -> Result<Self, BrowserLockError> {
        let locks = navigator
            .unchecked_ref::<LockNavigator>()
            .locks()
            .map_err(|error| JsInteropError::new("Accessing Web Locks", error))?;
        let value: &JsValue = locks.as_ref();
        if value.is_null() || value.is_undefined() {
            return Err(BrowserLockError::Unavailable);
        }
        Ok(locks)
    }
}

impl BrowserLockService {
    pub fn new(manager: LockManager) -> Self {
        Self(Rc::new(manager))
    }

    pub async fn hold_shared_until_pagehide(
        &self,
        name: &str,
        target: &EventTarget,
    ) -> Result<(), BrowserLockError> {
        let promise = hold_shared_until_pagehide(&self.0, name, target)
            .map_err(|error| JsInteropError::new("Acquiring shared Web Lock", error))?;
        JsFuture::from(promise)
            .await
            .map_err(|error| JsInteropError::new("Acquiring shared Web Lock", error))?;
        Ok(())
    }

    pub async fn held_count(&self, name: &str) -> Result<usize, BrowserLockError> {
        let promise = self
            .0
            .query()
            .map_err(|error| JsInteropError::new("Querying Web Locks", error))?;
        let snapshot = JsFuture::from(promise)
            .await
            .map_err(|error| JsInteropError::new("Reading Web Locks snapshot", error))?;
        let snapshot: LockSnapshotResponse = snapshot.unchecked_into();
        let held = snapshot
            .held()
            .map_err(|error| JsInteropError::new("Reading held Web Locks", error))?
            .dyn_into::<Array>()
            .map_err(|_| BrowserLockError::InvalidSnapshot("held locks"))?;
        let mut count = 0;
        for lock in held.iter() {
            let lock: LockInfoResponse = lock.unchecked_into();
            let lock_name = lock
                .name()
                .map_err(|error| JsInteropError::new("Reading Web Lock name", error))?
                .as_string()
                .ok_or(BrowserLockError::InvalidSnapshot("lock name"))?;
            if lock_name == name {
                count += 1;
            }
        }
        Ok(count)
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

    pub async fn exclusive<T, E, F, Fut>(&self, name: &'static str, operation: F) -> Result<T, E>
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
