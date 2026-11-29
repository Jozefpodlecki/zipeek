use web_sys::MediaStreamTrack;

use js_sys::Function;

use js_sys::{Array, ArrayBuffer, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AudioBuffer, AudioContext, Blob, BlobPropertyBag, MediaStream, Url, Window};

pub(super) struct RecordingDeadline {
    window: Window,
    timer: i32,
}

impl RecordingDeadline {
    pub fn new(
        window: &Window,
        resolve: &Function,
        maximum_ms: i32,
    ) -> Result<Self, JsValue> {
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

pub(super) fn stop_tracks(stream: &MediaStream) {
    for track in stream.get_tracks().iter() {
        if let Ok(track) = track.dyn_into::<MediaStreamTrack>() {
            track.stop();
        }
    }
}

pub(super) fn wav_blob(bytes: &[u8]) -> Result<Blob, JsValue> {
    let parts = Array::new();
    parts.push(&Uint8Array::from(bytes));
    let options = BlobPropertyBag::new();
    options.set_type("audio/wav");
    Blob::new_with_u8_array_sequence_and_options(&parts, &options)
}

pub(super) struct ObjectUrl(Option<String>);

impl ObjectUrl {
    pub(super) fn from_blob(blob: &Blob) -> Result<Self, JsValue> {
        Ok(Self(Some(Url::create_object_url_with_blob(blob)?)))
    }

    pub(super) fn as_str(&self) -> &str {
        self.0.as_deref().unwrap_or_default()
    }

    pub(super) fn into_string(mut self) -> String {
        self.0.take().unwrap_or_default()
    }
}

impl Drop for ObjectUrl {
    fn drop(&mut self) {
        if let Some(url) = self.0.take() {
            let _ = Url::revoke_object_url(&url);
        }
    }
}

pub(super) struct AudioDecoder {
    context: AudioContext,
    closed: bool,
}

impl AudioDecoder {
    pub(super) fn new() -> Result<Self, JsValue> {
        Ok(Self {
            context: AudioContext::new()?,
            closed: false,
        })
    }

    pub(super) async fn decode(&self, bytes: &ArrayBuffer) -> Result<AudioBuffer, JsValue> {
        let promise = self.context.decode_audio_data(bytes)?;
        JsFuture::from(promise).await?.dyn_into::<AudioBuffer>()
    }

    pub(super) async fn close(&mut self) {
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
