use std::{cell::RefCell, rc::Rc};

use js_sys::{Function, Promise};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, Blob, HtmlAudioElement, Url};

struct Playback {
    audio: HtmlAudioElement,
    url: String,
    abort: AbortController,
}

impl Playback {
    fn new(blob: &Blob) -> Result<Self, JsValue> {
        let abort = AbortController::new()?;
        let url = Url::create_object_url_with_blob(blob)?;
        match HtmlAudioElement::new_with_src(&url) {
            Ok(audio) => Ok(Self { audio, url, abort }),
            Err(error) => {
                let _ = Url::revoke_object_url(&url);
                Err(error)
            }
        }
    }

    fn stop(&self) {
        self.abort.abort();
        let _ = self.audio.pause();
    }
}

impl Drop for Playback {
    fn drop(&mut self) {
        self.stop();
        let _ = self.audio.remove_attribute("src");
        self.audio.load();
        let _ = Url::revoke_object_url(&self.url);
    }
}

#[derive(Clone, Default)]
pub struct RecordedAudioPlayer(Rc<RefCell<Option<Rc<Playback>>>>);

impl RecordedAudioPlayer {
    pub fn cancel(&self) {
        if let Some(playback) = self.0.borrow_mut().take() {
            playback.stop();
        }
    }

    pub async fn play(&self, clip: &Blob, on_started: impl FnOnce()) -> Result<(), JsValue> {
        self.cancel();
        let playback = Rc::new(Playback::new(clip)?);
        *self.0.borrow_mut() = Some(playback.clone());
        let result = wait_for_playback(&playback, on_started).await;
        let mut current = self.0.borrow_mut();
        if current
            .as_ref()
            .is_some_and(|active| Rc::ptr_eq(active, &playback))
        {
            current.take();
        }
        result
    }
}

async fn wait_for_playback(
    playback: &Playback,
    on_started: impl FnOnce(),
) -> Result<(), JsValue> {
    let audio = &playback.audio;
    let resolver = Rc::new(RefCell::new(None::<Function>));
    let finished = Promise::new(&mut {
        let resolver = resolver.clone();
        move |resolve, _reject| {
            *resolver.borrow_mut() = Some(resolve);
        }
    });
    let resolve_event = |success: bool| {
        let resolver = resolver.clone();
        Closure::<dyn FnMut()>::new(move || {
            if let Some(resolve) = resolver.borrow_mut().take() {
                let _ = resolve.call1(&JsValue::NULL, &JsValue::from_bool(success));
            }
        })
    };
    let on_end = resolve_event(true);
    let on_error = resolve_event(false);
    let on_abort = resolve_event(false);
    let signal = playback.abort.signal();
    signal.add_event_listener_with_callback("abort", on_abort.as_ref().unchecked_ref())?;
    audio.set_onended(Some(on_end.as_ref().unchecked_ref()));
    audio.set_onerror(Some(on_error.as_ref().unchecked_ref()));
    let result = async {
        JsFuture::from(audio.play()?).await?;
        on_started();
        let completed = JsFuture::from(finished).await?.as_bool() == Some(true);
        if completed && !signal.aborted() {
            Ok(())
        } else {
            Err(JsValue::from_str(
                "Recorded audio playback failed or was cancelled",
            ))
        }
    }
    .await;
    audio.set_onended(None);
    audio.set_onerror(None);
    let _ = signal.remove_event_listener_with_callback("abort", on_abort.as_ref().unchecked_ref());
    result
}
