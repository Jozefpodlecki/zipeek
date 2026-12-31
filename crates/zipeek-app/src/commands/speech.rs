#[cfg(desktop)]
use tauri::State;
use tauri::{AppHandle, Manager, command};

use super::error::CommandError;
use zipeek_native::services::speech::*;

#[command]
pub async fn speech_request(
    app: AppHandle,
    operation: String,
    bytes: Vec<u8>,
) -> Result<SpeechReply, CommandError> {
    #[cfg(desktop)]
    return Ok(app
        .state::<NativeSpeech>()
        .request(operation, bytes)
        .await?);
    #[cfg(target_os = "android")]
    return Ok(app
        .state::<crate::remote_speech::AndroidSpeechConnection>()
        .request(operation, bytes)
        .await?);
}

#[cfg(desktop)]
#[command]
pub async fn reveal_speech_cache(service: State<'_, NativeSpeech>) -> Result<(), CommandError> {
    Ok(service.reveal_cache_directory().await?)
}
