use std::rc::Rc;

use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::Blob;

use super::{
    error::SpeechError,
    lifecycle::OperationGuard,
    media::wav_blob,
    operation::{LOCAL, OperationKind, SpeechGeneration, active, begin, cancel, rejected},
    prepared::PreparedSpeechAudio,
};
use crate::audio::{PlaybackCompletion, PlaybackMedia};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeechPlayback(SpeechGeneration);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpeechPlaybackStatus {
    Waiting,
    Playing(f64),
    Finished,
    Interrupted,
}

impl SpeechPlayback {
    fn install(generation: SpeechGeneration, blob: &Blob) -> Result<Rc<PlaybackMedia>, JsValue> {
        if !active(generation) {
            return Err(SpeechError::Cancelled.into());
        }
        let media = Rc::new(PlaybackMedia::new(blob)?);
        LOCAL.with(|cell| {
            cell.borrow_mut().playback = Some(media.clone());
        });
        Ok(media)
    }

    fn media(self) -> Option<Rc<PlaybackMedia>> {
        if !active(self.0) {
            return None;
        }
        LOCAL.with(|cell| cell.borrow().playback.clone())
    }

    pub fn status(self) -> SpeechPlaybackStatus {
        let Some(media) = self.media() else {
            return SpeechPlaybackStatus::Interrupted;
        };
        let audio = media.element();
        if audio.ended() {
            return SpeechPlaybackStatus::Finished;
        }
        if audio.paused() {
            return SpeechPlaybackStatus::Interrupted;
        }
        match media.progress() {
            Some(fraction) => SpeechPlaybackStatus::Playing(fraction),
            None => SpeechPlaybackStatus::Waiting,
        }
    }

    pub fn seek(self, fraction: f64) -> bool {
        self.media().is_some_and(|media| media.seek(fraction))
    }

    pub fn stop(self) {
        if active(self.0) {
            cancel();
        }
    }
}

async fn play_to_end(blob: &Blob, on_started: impl FnOnce(SpeechPlayback)) -> Result<(), JsValue> {
    let (generation, abort) = begin(OperationKind::Playback)?;
    let _operation = OperationGuard::new(generation);
    let media = SpeechPlayback::install(generation, blob)?;
    let result = media
        .play_to_end(abort.signal(), || on_started(SpeechPlayback(generation)))
        .await;
    if !active(generation) {
        return Err(SpeechError::Cancelled.into());
    }
    match result? {
        PlaybackCompletion::Ended => Ok(()),
        PlaybackCompletion::Failed => Err(SpeechError::PlaybackFailed.into()),
        PlaybackCompletion::Cancelled => Err(SpeechError::Cancelled.into()),
    }
}

pub async fn play_recorded_wav(
    wav: &[u8],
    on_started: impl FnOnce(SpeechPlayback),
) -> Result<(), JsValue> {
    if wav.len() < 44 || wav.len() > 8_000_000 {
        return Err(rejected("Invalid recorded WAV size"));
    }
    let blob = wav_blob(wav)?;
    play_to_end(&blob, on_started).await
}

pub async fn play_prepared_reference(
    audio: &PreparedSpeechAudio,
    on_started: impl FnOnce(SpeechPlayback),
) -> Result<(), JsValue> {
    play_to_end(audio.blob(), on_started).await
}

pub async fn play_matching_audio(audio: &PreparedSpeechAudio) -> Result<SpeechPlayback, JsValue> {
    let (generation, _) = begin(OperationKind::Playback)?;
    let operation = OperationGuard::new(generation);
    let media = SpeechPlayback::install(generation, audio.blob())?;
    let started = JsFuture::from(media.element().play()?).await;
    if !active(generation) {
        return Err(SpeechError::Cancelled.into());
    }
    started?;
    operation.retain_playback();
    Ok(SpeechPlayback(generation))
}
