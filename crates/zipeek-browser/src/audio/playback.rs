use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use js_sys::{Function, Promise};
use wasm_bindgen::{JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, AbortSignal, Blob, HtmlAudioElement};

use super::PlaybackListeners;
use crate::object_url::ObjectUrl;

pub(crate) struct PlaybackMedia {
    audio: HtmlAudioElement,
    _url: ObjectUrl,
    detached: Cell<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlaybackCompletion {
    Ended,
    Failed,
    Cancelled,
}

impl PlaybackMedia {
    pub fn new(blob: &Blob) -> Result<Self, JsValue> {
        let url = ObjectUrl::from_blob(blob)?;
        let audio = HtmlAudioElement::new_with_src(url.as_str())?;
        web_sys::console::debug_1(&JsValue::from_str(&format!(
            r#"{{"event":"audio_playback_created","volume":{},"muted":{},"playback_rate":{}}}"#,
            audio.volume(),
            audio.muted(),
            audio.playback_rate(),
        )));
        Ok(Self {
            audio,
            _url: url,
            detached: Cell::new(false),
        })
    }

    #[cfg(feature = "local-speech")]
    pub fn element(&self) -> &HtmlAudioElement {
        &self.audio
    }

    pub fn stop(&self) {
        if !self.detached.replace(true) {
            let _ = self.audio.pause();
            let _ = self.audio.remove_attribute("src");
            self.audio.load();
        }
    }

    #[cfg(feature = "local-speech")]
    pub fn progress(&self) -> Option<f64> {
        if self.detached.get() {
            return None;
        }
        let duration = self.audio.duration();
        let current = self.audio.current_time();
        if !duration.is_finite() || duration <= 0.0 || !current.is_finite() {
            return None;
        }
        Some((current / duration).clamp(0.0, 1.0))
    }

    #[cfg(feature = "local-speech")]
    pub fn seek(&self, fraction: f64) -> bool {
        if self.detached.get() || !fraction.is_finite() {
            return false;
        }
        let duration = self.audio.duration();
        if !duration.is_finite() || duration <= 0.0 {
            return false;
        }
        self.audio
            .set_current_time(fraction.clamp(0.0, 1.0) * duration);
        true
    }

    pub async fn play_to_end(
        &self,
        signal: AbortSignal,
        on_started: impl FnOnce(),
    ) -> Result<PlaybackCompletion, JsValue> {
        if signal.aborted() {
            return Ok(PlaybackCompletion::Cancelled);
        }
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
        let _listeners =
            PlaybackListeners::new(&self.audio, signal.clone(), on_end, on_error, on_abort)?;
        let started = JsFuture::from(self.audio.play()?).await;
        if signal.aborted() {
            return Ok(PlaybackCompletion::Cancelled);
        }
        started?;
        on_started();
        let completed = JsFuture::from(finished).await?.as_bool() == Some(true);
        Ok(if signal.aborted() {
            PlaybackCompletion::Cancelled
        } else if completed {
            PlaybackCompletion::Ended
        } else {
            PlaybackCompletion::Failed
        })
    }
}

impl Drop for PlaybackMedia {
    fn drop(&mut self) {
        self.stop();
    }
}

struct Playback {
    media: PlaybackMedia,
    abort: AbortController,
}

impl Playback {
    fn new(blob: &Blob) -> Result<Self, JsValue> {
        Ok(Self {
            media: PlaybackMedia::new(blob)?,
            abort: AbortController::new()?,
        })
    }

    fn stop(&self) {
        self.abort.abort();
        self.media.stop();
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
        match playback
            .media
            .play_to_end(playback.abort.signal(), on_started)
            .await?
        {
            PlaybackCompletion::Ended => Ok(()),
            PlaybackCompletion::Failed | PlaybackCompletion::Cancelled => {
                Err(JsValue::from_str("Audio playback failed or was cancelled"))
            }
        }
    }
}
