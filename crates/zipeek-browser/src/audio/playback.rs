use std::{cell::RefCell, rc::Rc};

use js_sys::{Function, Promise};
use wasm_bindgen::{JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, Blob, HtmlAudioElement};

use super::PlaybackListeners;
use crate::object_url::ObjectUrl;

struct Playback {
    audio: HtmlAudioElement,
    _url: ObjectUrl,
    abort: AbortController,
}

impl Playback {
    fn new(blob: &Blob) -> Result<Self, JsValue> {
        let abort = AbortController::new()?;
        let url = ObjectUrl::from_blob(blob)?;
        let audio = HtmlAudioElement::new_with_src(url.as_str())?;
        Ok(Self {
            audio,
            _url: url,
            abort,
        })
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
    }
}

#[derive(Clone, Default)]
pub struct AudioPlayer(Rc<RefCell<Option<Rc<Playback>>>>);

struct PlaybackLease<'a> {
    player: &'a AudioPlayer,
    playback: Rc<Playback>,
}

impl Drop for PlaybackLease<'_> {
    fn drop(&mut self) {
        self.playback.stop();
        let mut current = self.player.0.borrow_mut();
        if current
            .as_ref()
            .is_some_and(|active| Rc::ptr_eq(active, &self.playback))
        {
            current.take();
        }
    }
}

impl AudioPlayer {
    pub fn cancel(&self) {
        let playback = self.0.borrow_mut().take();
        if let Some(playback) = playback {
            playback.stop();
        }
    }

    pub async fn play(&self, clip: &Blob, on_started: impl FnOnce()) -> Result<(), JsValue> {
        self.cancel();
        let playback = Rc::new(Playback::new(clip)?);
        *self.0.borrow_mut() = Some(playback.clone());
        let _lease = PlaybackLease {
            player: self,
            playback: Rc::clone(&playback),
        };
        wait_for_playback(&playback, on_started).await
    }
}

async fn wait_for_playback(playback: &Playback, on_started: impl FnOnce()) -> Result<(), JsValue> {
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
    let _listeners = PlaybackListeners::new(audio, signal.clone(), on_end, on_error, on_abort)?;
    let result = async {
        JsFuture::from(audio.play()?).await?;
        on_started();
        let completed = JsFuture::from(finished).await?.as_bool() == Some(true);
        if completed && !signal.aborted() {
            Ok(())
        } else {
            Err(JsValue::from_str("Audio playback failed or was cancelled"))
        }
    }
    .await;
    result
}
