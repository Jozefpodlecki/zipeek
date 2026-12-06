use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{AbortSignal, BlobEvent, HtmlAudioElement, MediaRecorder, RecordingState};

use super::{SpeechGeneration, active, cancel};

pub(super) struct OperationGuard(Option<SpeechGeneration>);

impl OperationGuard {
    pub fn new(generation: SpeechGeneration) -> Self {
        Self(Some(generation))
    }

    pub fn retain_playback(mut self) {
        self.0 = None;
    }
}

impl Drop for OperationGuard {
    fn drop(&mut self) {
        if self.0.is_some_and(active) {
            cancel();
        }
    }
}

pub(super) struct PlaybackListeners {
    audio: HtmlAudioElement,
    signal: AbortSignal,
    _on_end: Closure<dyn FnMut()>,
    _on_error: Closure<dyn FnMut()>,
    on_abort: Closure<dyn FnMut()>,
}

impl PlaybackListeners {
    pub fn new(
        audio: &HtmlAudioElement,
        signal: AbortSignal,
        on_end: Closure<dyn FnMut()>,
        on_error: Closure<dyn FnMut()>,
        on_abort: Closure<dyn FnMut()>,
    ) -> Result<Self, JsValue> {
        signal.add_event_listener_with_callback("abort", on_abort.as_ref().unchecked_ref())?;
        audio.set_onended(Some(on_end.as_ref().unchecked_ref()));
        audio.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        Ok(Self {
            audio: audio.clone(),
            signal,
            _on_end: on_end,
            _on_error: on_error,
            on_abort,
        })
    }
}

impl Drop for PlaybackListeners {
    fn drop(&mut self) {
        self.audio.set_onended(None);
        self.audio.set_onerror(None);
        let _ = self
            .signal
            .remove_event_listener_with_callback("abort", self.on_abort.as_ref().unchecked_ref());
    }
}

pub(super) struct RecorderListeners {
    recorder: MediaRecorder,
    _on_data: Closure<dyn FnMut(BlobEvent)>,
    _on_stop: Option<Closure<dyn FnMut()>>,
}

impl RecorderListeners {
    pub fn new(recorder: &MediaRecorder, on_data: Closure<dyn FnMut(BlobEvent)>) -> Self {
        recorder.set_ondataavailable(Some(on_data.as_ref().unchecked_ref()));
        Self {
            recorder: recorder.clone(),
            _on_data: on_data,
            _on_stop: None,
        }
    }

    pub fn on_stop(&mut self, callback: Closure<dyn FnMut()>) {
        self.recorder
            .set_onstop(Some(callback.as_ref().unchecked_ref()));
        self._on_stop = Some(callback);
    }
}

impl Drop for RecorderListeners {
    fn drop(&mut self) {
        self.recorder.set_ondataavailable(None);
        self.recorder.set_onstop(None);
        if self.recorder.state() != RecordingState::Inactive {
            let _ = self.recorder.stop();
        }
    }
}
