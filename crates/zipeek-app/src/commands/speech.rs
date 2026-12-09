use tauri::{State, command};

use super::error::CommandError;
use zipeek_native::services::speech::{NativeSpeech, SpeechReply};

#[command]
pub async fn speech_request(
    operation: String,
    bytes: Vec<u8>,
    service: State<'_, NativeSpeech>,
) -> Result<SpeechReply, CommandError> {
    Ok(service.request(operation, bytes).await?)
}
