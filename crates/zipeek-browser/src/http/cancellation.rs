use super::{HttpError, HttpStage};
use std::{ops::Deref, rc::Rc};
use wasm_bindgen::JsValue;
use web_sys::{AbortController, AbortSignal};

struct RequestLease(AbortController);

impl Deref for RequestLease {
    type Target = AbortController;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Drop for RequestLease {
    fn drop(&mut self) {
        self.abort();
    }
}

#[derive(Clone)]
pub struct RequestCancellation(Rc<RequestLease>);

impl RequestCancellation {
    pub fn new() -> Result<Self, HttpError> {
        AbortController::new()
            .map(|controller| Self(Rc::new(RequestLease(controller))))
            .map_err(|error| HttpError::browser(HttpStage::Cancellation, error))
    }

    pub fn cancel(&self) {
        self.0.abort();
    }

    pub fn cancelled(&self) -> bool {
        self.0.signal().aborted()
    }

    pub fn require_active(&self) -> Result<(), HttpError> {
        if self.cancelled() {
            Err(HttpError::Cancelled)
        } else {
            Ok(())
        }
    }

    pub(super) fn signal(&self) -> AbortSignal {
        self.0.signal()
    }

    pub(super) fn transport_error(&self, stage: HttpStage, error: JsValue) -> HttpError {
        if self.cancelled() {
            HttpError::Cancelled
        } else {
            HttpError::browser(stage, error)
        }
    }
}
