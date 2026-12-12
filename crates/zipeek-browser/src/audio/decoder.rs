use js_sys::ArrayBuffer;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AudioBuffer, AudioContext, Blob};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecodedAudioMetadata {
    pub duration_seconds: f64,
    pub sample_rate: f32,
    pub channels: u32,
}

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

    pub async fn inspect(blob: &Blob) -> Result<DecodedAudioMetadata, JsValue> {
        let bytes: ArrayBuffer = JsFuture::from(blob.array_buffer()).await?.dyn_into()?;
        let mut decoder = Self::new()?;
        let result = decoder
            .decode(&bytes)
            .await
            .map(|buffer| DecodedAudioMetadata {
                duration_seconds: buffer.duration(),
                sample_rate: buffer.sample_rate(),
                channels: buffer.number_of_channels(),
            });
        decoder.close().await;
        result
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
