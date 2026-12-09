use js_sys::{ArrayBuffer, Uint8Array};
use thiserror::Error;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortSignal, Request, RequestCache, RequestInit, Response, Url, Window};

use zipeek_browser::js_interop::JsInteropError;

#[derive(Debug, Error)]
pub enum HttpError {
    #[error("{0}")]
    Request(#[source] JsInteropError),
    #[error("{0}")]
    Network(#[source] JsInteropError),
    #[error("{operation}: request timed out after {timeout_ms} ms")]
    Timeout {
        operation: &'static str,
        timeout_ms: u32,
        #[source]
        source: JsInteropError,
    },
    #[error("{operation}: HTTP {status}")]
    Status {
        operation: &'static str,
        status: u16,
    },
    #[error("{operation}: invalid HTTP response")]
    InvalidResponse { operation: &'static str },
    #[error("{operation}: invalid HTTP response buffer")]
    InvalidBuffer { operation: &'static str },
    #[error("{0}")]
    Body(#[source] JsInteropError),
}

pub struct HttpRequest<'a> {
    pub url: &'a Url,
    pub cache: Option<RequestCache>,
    pub timeout_ms: u32,
    pub operation: &'static str,
}

impl HttpRequest<'_> {
    fn failed(&self, deadline: &AbortSignal, error: JsValue, reading_body: bool) -> HttpError {
        let source = JsInteropError::new(self.operation, error);
        if deadline.aborted() {
            HttpError::Timeout {
                operation: self.operation,
                timeout_ms: self.timeout_ms,
                source,
            }
        } else if reading_body {
            HttpError::Body(source)
        } else {
            HttpError::Network(source)
        }
    }
}

#[derive(Clone)]
pub struct HttpService(Window);

impl HttpService {
    pub fn new(window: Window) -> Self {
        Self(window)
    }

    pub async fn get(&self, request: HttpRequest<'_>) -> Result<Vec<u8>, HttpError> {
        let options = RequestInit::new();
        if let Some(cache) = request.cache.clone() {
            options.set_cache(cache);
        }
        let deadline = AbortSignal::timeout_with_u32(request.timeout_ms);
        options.set_signal(Some(&deadline));
        let browser_request = Request::new_with_str_and_init(&request.url.href(), &options)
            .map_err(|error| {
                HttpError::Request(JsInteropError::new("Creating HTTP request", error))
            })?;
        let response = JsFuture::from(self.0.fetch_with_request(&browser_request))
            .await
            .map_err(|error| request.failed(&deadline, error, false))?
            .dyn_into::<Response>()
            .map_err(|_| HttpError::InvalidResponse {
                operation: request.operation,
            })?;
        if !response.ok() {
            return Err(HttpError::Status {
                operation: request.operation,
                status: response.status(),
            });
        }
        let pending = response
            .array_buffer()
            .map_err(|error| request.failed(&deadline, error, true))?;
        let buffer = JsFuture::from(pending)
            .await
            .map_err(|error| request.failed(&deadline, error, true))?
            .dyn_into::<ArrayBuffer>()
            .map_err(|_| HttpError::InvalidBuffer {
                operation: request.operation,
            })?;
        Ok(Uint8Array::new(&buffer).to_vec())
    }
}
