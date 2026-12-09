mod browser_stt;
mod provider;
pub use provider::{
    NoSpeechProvider, SpeechAvailability, SpeechOperation, SpeechProvider, SttProvider, TtsProvider,
};
mod components;
mod hooks;
mod record;
mod service;

pub use hooks::use_speech_service;

pub use components::audio_waveform::{AudioWaveform, WaveformActivity};
pub use components::listen_button::ListenButton;
pub use components::speaking_recorder::SpeakingRecorder;
pub use record::RecordPage;
pub use service::{E2E_SETTINGS_KEY, SpeechMode, SpeechService, speech_mode};
pub use service::{
    MicrophoneStatus, PlaybackTicket, PreparedPronunciation, PronunciationSource,
    RecordedAudioStatus, RecordingAsset, RecordingPage, RECORDING_PAGE_SIZE, SpeechError,
};
