use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{BlobEvent, MediaRecorder, RecordingState};

use super::operation::{SpeechGeneration, active, cancel};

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
