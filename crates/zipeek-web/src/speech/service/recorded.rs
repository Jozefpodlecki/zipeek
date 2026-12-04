use std::{cell::RefCell, future::Future, rc::Rc};

use futures::future::{FutureExt, LocalBoxFuture, Shared};
use gloo::net::http::Request;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, Response, Url, Window};
use zipeek_browser::recorded_audio::RecordedAudioPlayer;

use super::{audio_index::AudioIndex, state::SpeechState};

type Cached<T> = Rc<RefCell<Option<Shared<LocalBoxFuture<'static, Result<Rc<T>, String>>>>>>;

#[derive(Clone)]
pub struct RecordedSpeechService {
    window: Window,
    index: Cached<AudioIndex>,
    archive: Cached<Blob>,
    player: RecordedAudioPlayer,
}

impl RecordedSpeechService {
    pub(super) fn new(window: &Window) -> Self {
        Self {
            window: window.clone(),
            index: Default::default(),
            archive: Default::default(),
            player: RecordedAudioPlayer::default(),
        }
    }

    pub fn cancel(&self) {
        self.player.cancel();
    }

    pub fn clear_failed_loads(&self) {
        clear_failed(&self.index);
        clear_failed(&self.archive);
    }

    fn url(&self, path: &str) -> Result<String, String> {
        let base = self
            .window
            .document()
            .and_then(|document| document.base_uri().ok().flatten())
            .ok_or("Missing document base URL")?;
        Url::new_with_base(path, &base)
            .map(|url| url.href())
            .map_err(|error| format!("Invalid audio asset URL: {error:?}"))
    }

    async fn load_index(&self) -> Result<Rc<AudioIndex>, String> {
        let url = self.url("audio-lookup.json")?;
        cached(&self.index, async move {
            let response = Request::get(&url)
                .send()
                .await
                .map_err(|error| error.to_string())?;
            if !response.ok() {
                return Err(format!("Audio index HTTP {}", response.status()));
            }
            let index: AudioIndex = response.json().await.map_err(|error| error.to_string())?;
            index.validate()?;
            Ok(Rc::new(index))
        })
        .await
    }

    async fn load_archive(&self, index: &AudioIndex) -> Result<Rc<Blob>, String> {
        let url = self.url(&format!("audio.data?revision={}", index.revision))?;
        let window = self.window.clone();
        let length = index.byte_length;
        cached(&self.archive, async move {
            let response: Response = JsFuture::from(window.fetch_with_str(&url))
                .await
                .map_err(|error| format!("Audio fetch: {error:?}"))?
                .dyn_into()
                .map_err(|error| format!("Invalid audio response: {error:?}"))?;
            if !response.ok() {
                return Err(format!("Audio archive HTTP {}", response.status()));
            }
            let promise = response
                .blob()
                .map_err(|error| format!("Audio response: {error:?}"))?;
            let blob: Blob = JsFuture::from(promise)
                .await
                .map_err(|error| format!("Audio download: {error:?}"))?
                .dyn_into()
                .map_err(|error| format!("Invalid audio blob: {error:?}"))?;
            if blob.size() != length as f64 {
                return Err("Audio archive length does not match index".into());
            }
            Ok(Rc::new(blob))
        })
        .await
    }

    pub async fn play(
        &self,
        text: &str,
        reading: Option<&str>,
        request_id: u64,
        state: &SpeechState,
        on_started: impl Fn(),
    ) -> Result<bool, String> {
        let index = self.load_index().await?;
        if !state.is_current(request_id) {
            return Ok(false);
        }
        let Some(clips) = index.clips(text, reading) else {
            return Ok(false);
        };
        let archive = self.load_archive(&index).await?;
        for [start, length] in clips {
            if !state.is_current(request_id) {
                return Ok(false);
            }
            let end = start.checked_add(length).ok_or("Audio clip overflow")?;
            let clip = archive
                .slice_with_f64_and_f64_and_content_type(start as f64, end as f64, "audio/mpeg")
                .map_err(|error| format!("Cannot slice audio: {error:?}"))?;
            self.player
                .play(&clip, &on_started)
                .await
                .map_err(|error| format!("Recorded audio playback: {error:?}"))?;
        }
        Ok(true)
    }
}

async fn cached<T: 'static>(
    slot: &Cached<T>,
    load: impl Future<Output = Result<Rc<T>, String>> + 'static,
) -> Result<Rc<T>, String> {
    let future = {
        let mut slot = slot.borrow_mut();
        slot.get_or_insert_with(|| load.boxed_local().shared())
            .clone()
    };
    future.await
}

fn clear_failed<T>(slot: &Cached<T>) {
    let mut value = slot.borrow_mut();
    if value
        .as_ref()
        .and_then(|future| future.peek())
        .is_some_and(Result::is_err)
    {
        value.take();
    }
}
