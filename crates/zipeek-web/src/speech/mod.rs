mod components;
mod hooks;
mod record;
mod service;

pub use hooks::use_speech_service;

pub use components::audio_waveform::{AudioWaveform, WaveformActivity};
pub use components::listen_button::ListenButton;
pub use components::prepared_audio_player::{PreparedAudioLayout, PreparedAudioPlayer};
pub use components::speaking_recorder::SpeakingRecorder;
pub use record::RecordPage;
pub use service::{
    AcousticComparison, MicrophoneStatus, PlaybackTicket, PreparedPronunciation,
    PronunciationDownloadError, PronunciationSource, RECORDING_PAGE_SIZE, RecordedAudioStatus, RecordingAsset,
    RecordingSearchPage, ReferenceMeasurement, SpeechError,
};
pub use service::{E2E_SETTINGS_KEY, SpeechMode, SpeechService, speech_mode};
