use js_sys::Function;

use js_sys::{Array, Uint8Array};
use wasm_bindgen::JsValue;
use web_sys::{Blob, BlobPropertyBag, Window};

pub(super) struct RecordingDeadline {
    window: Window,
    timer: i32,
}

impl RecordingDeadline {
    pub fn new(window: &Window, resolve: &Function, maximum_ms: i32) -> Result<Self, JsValue> {
        let timer =
            window.set_timeout_with_callback_and_timeout_and_arguments_0(resolve, maximum_ms)?;
        Ok(Self {
            window: window.clone(),
            timer,
        })
    }
}

impl Drop for RecordingDeadline {
    fn drop(&mut self) {
        self.window.clear_timeout_with_handle(self.timer);
    }
}

pub(super) fn wav_blob(bytes: &[u8]) -> Result<Blob, JsValue> {
    let parts = Array::new();
    parts.push(&Uint8Array::from(bytes));
    let options = BlobPropertyBag::new();
    options.set_type("audio/wav");
    Blob::new_with_u8_array_sequence_and_options(&parts, &options)
}

