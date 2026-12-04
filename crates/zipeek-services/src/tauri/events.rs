use js_sys::{Function, Promise, Reflect};
use serde::{Deserialize, de::DeserializeOwned};
use std::{
    cell::RefCell,
    future::poll_fn,
    rc::Rc,
    task::{Poll, Waker},
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::{JsFuture, spawn_local};

use super::{TauriClient, TauriError, error::message};

#[derive(Deserialize)]
struct Event<T> {
    payload: T,
}

pub struct TauriEvents {
    object: JsValue,
    listen: Function,
}

pub struct EventSubscription {
    unlisten: Function,
    _listener: Closure<dyn FnMut(JsValue)>,
}

#[derive(Default)]
struct PendingRegistration {
    result: Option<Result<EventSubscription, TauriError>>,
    waker: Option<Waker>,
}

impl EventSubscription {
    pub fn unsubscribe(self) {
        drop(self);
    }
}

impl Drop for EventSubscription {
    fn drop(&mut self) {
        let _ = self.unlisten.call0(&JsValue::UNDEFINED);
    }
}

impl TauriEvents {
    pub fn new(service: &TauriClient) -> Result<Self, TauriError> {
        let object = Reflect::get(service.runtime(), &JsValue::from_str("event"))
            .map_err(|error| TauriError::JavaScript(message(error)))?;
        if !object.is_object() || object.is_null() {
            return Err(TauriError::ApiUnavailable("event"));
        }
        let listen = Self::function(&object, "listen")?;
        Ok(Self { object, listen })
    }

    fn function(object: &JsValue, name: &'static str) -> Result<Function, TauriError> {
        Reflect::get(object, &JsValue::from_str(name))
            .map_err(|error| TauriError::JavaScript(message(error)))?
            .dyn_into::<Function>()
            .map_err(|_| TauriError::ApiUnavailable(name))
    }

    pub async fn listen<T, F>(
        &self,
        name: &str,
        mut handler: F,
    ) -> Result<EventSubscription, TauriError>
    where
        T: DeserializeOwned + 'static,
        F: FnMut(Result<T, TauriError>) + 'static,
    {
        let listener = Closure::<dyn FnMut(JsValue)>::new(move |value: JsValue| {
            let payload = serde_wasm_bindgen::from_value::<Event<T>>(value)
                .map(|event| event.payload)
                .map_err(|error| TauriError::Decode(error.to_string()));
            handler(payload);
        });
        let pending = self
            .listen
            .call2(&self.object, &JsValue::from_str(name), listener.as_ref())
            .map_err(|error| TauriError::JavaScript(message(error)))?
            .dyn_into::<Promise>()
            .map_err(|_| TauriError::InvalidResponse("event.listen"))?;
        let registration = Rc::new(RefCell::new(PendingRegistration::default()));
        let completion = registration.clone();
        spawn_local(async move {
            let result = JsFuture::from(pending)
                .await
                .map_err(|error| TauriError::JavaScript(message(error)))
                .and_then(|value| {
                    value
                        .dyn_into::<Function>()
                        .map_err(|_| TauriError::InvalidResponse("event.listen"))
                })
                .map(|unlisten| EventSubscription {
                    unlisten,
                    _listener: listener,
                });
            let waker = {
                let mut completion = completion.borrow_mut();
                completion.result = Some(result);
                completion.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        });
        poll_fn(move |context| {
            let mut registration = registration.borrow_mut();
            if let Some(result) = registration.result.take() {
                Poll::Ready(result)
            } else {
                registration.waker = Some(context.waker().clone());
                Poll::Pending
            }
        })
        .await
    }
}
