use zipeek_services::monitoring::with_timeout;
use wasm_bindgen::JsValue;
use zipeek_browser::{audio::AudioClips, local_speech};

#[derive(Clone, Default)]
pub struct LocalSpeechService;

impl LocalSpeechService {
    pub fn available(&self) -> bool {
        local_speech::allowed()
    }

    pub async fn synthesis_ready(&self) -> bool {
        if !self.available() {
            return false;
        }
        with_timeout(async {
            local_speech::service_capabilities()
                .await
                .map(|capabilities| capabilities.synthesis)
                .map_err(|error| format!("{error:?}"))
        })
        .await
        .unwrap_or(false)
    }

    pub async fn prepare(&self, text: &str) -> Result<AudioClips, JsValue> {
        AudioClips::new(vec![local_speech::synthesize_pronunciation(text).await?])
    }

    pub fn cancel(&self) {
        local_speech::cancel();
    }
}
