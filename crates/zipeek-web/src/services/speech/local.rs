use zipeek_browser::local_speech;

#[derive(Clone, Default)]
pub(super) struct LocalSpeechService;

impl LocalSpeechService {
    pub(super) fn available(&self) -> bool {
        local_speech::allowed()
    }

    pub(super) async fn play(&self, text: &str) -> Result<(), wasm_bindgen::JsValue> {
        local_speech::play_trusted_tts(text).await.map(|_| ())
    }

    pub(super) fn cancel(&self) {
        local_speech::cancel();
    }
}
