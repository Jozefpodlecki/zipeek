use std::sync::{Arc, Mutex};
use tauri::{State, command};
use zipeek_audio::{AudioService, PlaybackStatus};

#[derive(Default)]
pub struct NativeAudio(Arc<Mutex<Option<AudioService>>>);

impl NativeAudio {
    async fn execute<T: Send + 'static>(
        &self,
        operation: impl FnOnce(&AudioService) -> Result<T, zipeek_audio::AudioError> + Send + 'static,
    ) -> Result<T, String> {
        let state = Arc::clone(&self.0);
        tokio::task::spawn_blocking(move || {
            let mut service = state.lock().map_err(|error| error.to_string())?;
            if service.is_none() {
                *service = Some(AudioService::new().map_err(|error| error.to_string())?);
            }
            operation(service.as_ref().ok_or("audio unavailable")?)
                .map_err(|error| error.to_string())
        })
        .await
        .map_err(|error| error.to_string())?
    }
}

#[command]
pub async fn audio_play(bytes: Vec<u8>, audio: State<'_, NativeAudio>) -> Result<(), String> {
    audio.execute(move |service| service.play(bytes)).await
}

#[command]
pub async fn audio_stop(audio: State<'_, NativeAudio>) -> Result<(), String> {
    audio.execute(AudioService::stop).await
}

#[command]
pub async fn audio_pause(audio: State<'_, NativeAudio>) -> Result<(), String> {
    audio.execute(AudioService::pause).await
}

#[command]
pub async fn audio_resume(audio: State<'_, NativeAudio>) -> Result<(), String> {
    audio.execute(AudioService::resume).await
}

#[command]
pub async fn audio_status(audio: State<'_, NativeAudio>) -> Result<&'static str, String> {
    audio
        .execute(|service| {
            service.status().map(|status| match status {
                PlaybackStatus::Idle => "idle",
                PlaybackStatus::Playing => "playing",
                PlaybackStatus::Paused => "paused",
            })
        })
        .await
}
