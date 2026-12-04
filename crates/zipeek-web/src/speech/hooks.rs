use crate::speech::service::SpeechService;
use yew::prelude::*;

#[hook]
pub fn use_speech_service() -> SpeechService {
    use_context::<SpeechService>().expect("Application speech provider is required")
}
