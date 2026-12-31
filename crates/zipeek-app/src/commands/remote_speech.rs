use crate::remote_speech::AndroidSpeechConnection;
use tauri::{AppHandle, Manager, command};
use zipeek_application::service_providers::PairedServiceIdentity;

#[command]
pub async fn remote_speech_pairing(
    app: AppHandle,
) -> Result<Option<PairedServiceIdentity>, String> {
    app.state::<AndroidSpeechConnection>().identity().await
}

#[command]
pub async fn remote_speech_import(
    app: AppHandle,
    provisioned: Option<bool>,
) -> Result<PairedServiceIdentity, String> {
    app.state::<AndroidSpeechConnection>()
        .import(provisioned.unwrap_or(false))
        .await
}

#[command]
pub async fn remote_speech_disconnect(app: AppHandle) -> Result<(), String> {
    app.state::<AndroidSpeechConnection>().disconnect().await
}
