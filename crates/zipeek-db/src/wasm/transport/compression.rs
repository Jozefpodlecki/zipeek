use js_sys::{Array, Uint8Array};
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, ReadableStream, Response};

use zipeek_browser::js_interop::JsInteropError;
use super::DecompressionError;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = DecompressionStream)]
    type DecompressionStream;

    #[wasm_bindgen(constructor, catch)]
    fn new(format: &str) -> Result<DecompressionStream, JsValue>;

    #[wasm_bindgen(extends = ReadableStream, js_name = ReadableStream)]
    type CompressionInputStream;

    #[wasm_bindgen(method, catch, js_name = pipeThrough)]
    fn pipe_through(
        this: &CompressionInputStream,
        decoder: &DecompressionStream,
    ) -> Result<ReadableStream, JsValue>;
}

pub(super) struct GzipDecoder;

impl GzipDecoder {
    pub async fn decode(bytes: &[u8]) -> Result<Vec<u8>, DecompressionError> {
        let parts = Array::new();
        parts.push(&Uint8Array::from(bytes));
        let blob = Blob::new_with_u8_array_sequence(parts.as_ref()).map_err(|error| {
            DecompressionError::Blob(JsInteropError::new("Creating compressed blob", error))
        })?;
        let decoder = DecompressionStream::new("gzip").map_err(|error| {
            DecompressionError::Decoder(JsInteropError::new("Creating gzip decoder", error))
        })?;
        let input = blob.stream();
        let decoded = input
            .unchecked_ref::<CompressionInputStream>()
            .pipe_through(&decoder)
            .map_err(|error| {
                DecompressionError::Stream(JsInteropError::new("Decompressing dictionary", error))
            })?;
        let response = Response::new_with_opt_readable_stream(Some(&decoded)).map_err(|error| {
            DecompressionError::Stream(JsInteropError::new("Reading decompressed stream", error))
        })?;
        let data = JsFuture::from(response.array_buffer().map_err(|error| {
            DecompressionError::Read(JsInteropError::new("Reading decompressed bytes", error))
        })?)
        .await
        .map_err(|error| {
            DecompressionError::Read(JsInteropError::new("Reading decompressed bytes", error))
        })?;
        Ok(Uint8Array::new(&data).to_vec())
    }
}
