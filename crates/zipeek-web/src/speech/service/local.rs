use zipeek_browser::local_speech;

#[derive(Clone, Default)]
pub struct LocalSpeechService;

impl LocalSpeechService {
    pub fn available(&self) -> bool {
        local_speech::allowed()
    }

    pub async fn play(
        &self,
        text: &str,
        on_started: impl FnOnce(),
    ) -> Result<(), wasm_bindgen::JsValue> {
        local_speech::play_trusted_tts(text, on_started).await.map(|_| ())
    }

    pub fn cancel(&self) {
        local_speech::cancel();
    }
}
