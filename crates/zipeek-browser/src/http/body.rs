use super::{HttpError, HttpStage, RequestCancellation, ResponseLimit};
use js_sys::{Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{ReadableStreamDefaultReader, Response};

pub async fn read(
    response: &Response,
    limit: ResponseLimit,
    cancellation: &RequestCancellation,
) -> Result<Vec<u8>, HttpError> {
    cancellation.require_active()?;
    let Some(stream) = response.body() else {
        return Ok(Vec::new());
    };
    let headers = response.headers();
    let content_length = headers
        .get("Content-Length")
        .map_err(|error| cancellation.transport_error(HttpStage::Headers, error))?
        .and_then(|value| value.parse::<u64>().ok());
    let uncompressed = headers
        .get("Content-Encoding")
        .map_err(|error| cancellation.transport_error(HttpStage::Headers, error))?
        .is_none_or(|value| value.eq_ignore_ascii_case("identity"));
    if uncompressed && content_length.is_some_and(|length| length > limit.get() as u64) {
        let _ = JsFuture::from(stream.cancel()).await;
        return Err(HttpError::TooLarge { limit: limit.get() });
    }
    let reader = stream
        .get_reader()
        .dyn_into::<ReadableStreamDefaultReader>()
        .map_err(|_| HttpError::InvalidResponse)?;
    let result = read_chunks(&reader, limit, cancellation).await;
    if result.is_err() {
        let _ = JsFuture::from(reader.cancel()).await;
    }
    reader.release_lock();
    result
}

async fn read_chunks(
    reader: &ReadableStreamDefaultReader,
    limit: ResponseLimit,
    cancellation: &RequestCancellation,
) -> Result<Vec<u8>, HttpError> {
    let mut bytes = Vec::new();
    loop {
        cancellation.require_active()?;
        let result = JsFuture::from(reader.read())
            .await
            .map_err(|error| cancellation.transport_error(HttpStage::Body, error))?;
        cancellation.require_active()?;
        let done = Reflect::get(&result, &JsValue::from_str("done"))
            .map_err(|error| cancellation.transport_error(HttpStage::Body, error))?
            .as_bool()
            .ok_or(HttpError::InvalidResponse)?;
        if done {
            return Ok(bytes);
        }
        let chunk = Reflect::get(&result, &JsValue::from_str("value"))
            .map_err(|error| cancellation.transport_error(HttpStage::Body, error))?
            .dyn_into::<Uint8Array>()
            .map_err(|_| HttpError::InvalidResponse)?;
        let length = chunk.length() as usize;
        if length > limit.get().saturating_sub(bytes.len()) {
            return Err(HttpError::TooLarge { limit: limit.get() });
        }
        let start = bytes.len();
        bytes.resize(start + length, 0);
        chunk.copy_to(&mut bytes[start..]);
    }
}
