mod browser_stt;
mod components;
mod hooks;
mod record;
mod service;

pub use hooks::use_speech_service;

pub use browser_stt::test_mandarin;
pub use components::listen_button::ListenButton;
pub use components::speaking_recorder::SpeakingRecorder;
pub use record::RecordPage;
pub use service::{E2E_SETTINGS_KEY, SpeechMode, SpeechService, speech_mode};
