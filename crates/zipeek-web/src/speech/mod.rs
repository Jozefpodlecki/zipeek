mod browser_stt;
mod components;
mod hooks;
mod record;
mod service;

pub(crate) use hooks::use_speech_service;

pub(crate) use browser_stt::test_mandarin;
pub(crate) use components::listen_button::ListenButton;
pub(crate) use components::speaking_recorder::SpeakingRecorder;
pub(crate) use record::RecordPage;
pub(crate) use service::{E2E_SETTINGS_KEY, SpeechMode, SpeechService, speech_mode};
