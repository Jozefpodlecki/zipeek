use js_sys::ArrayBuffer;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AudioBuffer, AudioContext};

pub struct AudioDecoder {
    context: AudioContext,
    closed: bool,
}

impl AudioDecoder {
    pub fn new() -> Result<Self, JsValue> {
        Ok(Self {
            context: AudioContext::new()?,
            closed: false,
        })
    }

    pub async fn decode(&self, bytes: &ArrayBuffer) -> Result<AudioBuffer, JsValue> {
        let promise = self.context.decode_audio_data(bytes)?;
        JsFuture::from(promise).await?.dyn_into::<AudioBuffer>()
    }

    pub async fn close(&mut self) {
        if !self.closed {
            self.closed = true;
            if let Ok(promise) = self.context.close() {
                let _ = JsFuture::from(promise).await;
            }
        }
    }
}

impl Drop for AudioDecoder {
    fn drop(&mut self) {
        if !self.closed {
            let _ = self.context.close();
        }
    }
}
