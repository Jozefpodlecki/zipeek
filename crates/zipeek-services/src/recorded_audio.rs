use std::{cell::RefCell, collections::BTreeSet, future::Future, rc::Rc};

use futures::future::{FutureExt, LocalBoxFuture, Shared};
use gloo::net::http::Request;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, Response, Url, Window};
use zipeek_browser::audio::AudioClips;

use zipeek_application::speech::*;

type Cached<T> = Rc<RefCell<Option<Shared<LocalBoxFuture<'static, Result<Rc<T>, String>>>>>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedAudioStatus {
    pub revision: String,
    pub byte_length: usize,
    pub words: usize,
    pub syllables: usize,
}

#[derive(Clone)]
pub struct RecordedSpeechService {
    window: Window,
    index: Cached<AudioIndex>,
    archive: Cached<Blob>,
}

impl RecordedSpeechService {
    pub fn new(window: &Window) -> Self {
        Self {
            window: window.clone(),
            index: Default::default(),
            archive: Default::default(),
        }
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
        let url = self.url(&format!("audio.data?revision={}", index.revision()))?;
        let window = self.window.clone();
        let length = index.byte_length();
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

    pub async fn has_recordings(&self) -> Result<bool, String> {
        self.clear_failed_loads();
        let (words, syllables) = self.load_index().await?.counts();
        Ok(words > 0 || syllables > 0)
    }

    pub async fn status(&self) -> Result<RecordedAudioStatus, String> {
        self.clear_failed_loads();
        let index = self.load_index().await?;
        self.load_archive(&index).await?;
        let (words, syllables) = index.counts();
        Ok(RecordedAudioStatus {
            revision: index.revision().to_owned(),
            byte_length: index.byte_length(),
            words,
            syllables,
        })
    }

    pub async fn search(
        &self,
        query: &str,
        english_matches: &BTreeSet<String>,
        page: usize,
    ) -> Result<RecordingPage, String> {
        self.clear_failed_loads();
        Ok(self
            .load_index()
            .await?
            .search(query, english_matches, page))
    }

    pub async fn exact_blob(&self, asset: &RecordingAsset) -> Result<Blob, String> {
        self.clear_failed_loads();
        let index = self.load_index().await?;
        if !index.contains_asset(asset) {
            return Err("Recording identity is no longer valid".into());
        }
        let archive = self.load_archive(&index).await?;
        slice(&archive, asset.clip())
    }

    pub async fn prepare_syllables(
        &self,
        reading: &str,
    ) -> Result<Option<(AudioClips, Vec<String>)>, String> {
        let index = self.load_index().await?;
        let Some(references) = index.syllable_clips(reading) else {
            return Ok(None);
        };
        if !(1..=8).contains(&references.len()) {
            return Ok(None);
        }
        let archive = self.load_archive(&index).await?;
        let blobs = references
            .iter()
            .map(|(_, clip)| slice(&archive, *clip))
            .collect::<Result<Vec<_>, _>>()?;
        let labels = references.into_iter().map(|(reading, _)| reading).collect();
        AudioClips::new(blobs)
            .map(|clips| Some((clips, labels)))
            .map_err(|error| format!("Invalid reference audio: {error:?}"))
    }

    pub async fn prepare(
        &self,
        text: &str,
        reading: Option<&str>,
    ) -> Result<Option<(AudioClips, Vec<Clip>)>, String> {
        let index = self.load_index().await?;
        let Some(clips) = index.clips(text, reading) else {
            return Ok(None);
        };
        let archive = self.load_archive(&index).await?;
        let blobs = clips
            .iter()
            .map(|clip| slice(&archive, *clip))
            .collect::<Result<Vec<_>, _>>()?;
        AudioClips::new(blobs)
            .map(|audio| Some((audio, clips)))
            .map_err(|error| format!("Invalid recorded audio: {error:?}"))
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

fn slice(archive: &Blob, [start, length]: Clip) -> Result<Blob, String> {
    let end = start.checked_add(length).ok_or("Audio clip overflow")?;
    archive
        .slice_with_f64_and_f64_and_content_type(start as f64, end as f64, "audio/mpeg")
        .map_err(|error| format!("Cannot slice audio: {error:?}"))
}
