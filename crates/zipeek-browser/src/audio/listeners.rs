use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{AbortSignal, HtmlAudioElement};

pub struct PlaybackListeners {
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
