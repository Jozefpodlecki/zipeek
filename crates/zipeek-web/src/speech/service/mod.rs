use crate::dictionary::WordQueryService;
mod acoustic;
pub use acoustic::{AcousticComparison, ReferenceMeasurement};
mod browser;
mod local;
mod pronunciation;
mod state;

use crate::settings::PreferencesService;
use futures::channel::oneshot;
use serde::{Deserialize, Serialize};
use std::{
    cell::{Cell, RefCell},
    error::Error,
    fmt,
    rc::Rc,
};
use wasm_bindgen::JsValue;
use web_sys::{Blob, Window};
use zipeek_application::speech::{
    NoSpeechProvider, SpeechAvailability, SpeechOperation, SpeechProvider,
};
use zipeek_browser::speech::{self as browser_stt, BrowserRecognition, RecognitionError};
use zipeek_browser::{audio::AudioPlayer, local_speech};

use browser::BrowserSpeechService;
use local::LocalSpeechService;
pub use pronunciation::{PreparedPronunciation, PronunciationDownloadError};
pub use state::PlaybackTicket;
use state::SpeechState;
use zipeek_application::notifications::SpeechNotifications;
pub use zipeek_application::speech::PronunciationSource;
pub use zipeek_application::speech::{RECORDING_PAGE_SIZE, RecordingAsset, RecordingSearchPage};
use zipeek_browser::time::PerformanceClock;
pub use zipeek_services::recorded_audio::RecordedAudioStatus;
use zipeek_services::recorded_audio::RecordedSpeechService;

#[derive(Clone, Debug, PartialEq)]
pub enum SpeechError {
    InvalidText,
    Cancelled,
    PlaybackFailed,
    RecordedPlayback(String),
    AudioPlayback(JsValue),
    NoProvider(NoSpeechProvider),
    Preferences(String),
    Local(JsValue),
    Recognition(RecognitionError),
    BrowserUnavailable,
    Browser(JsValue),
}

impl fmt::Display for SpeechError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoProvider(error) => error.fmt(formatter),
            Self::Preferences(error) => {
                write!(formatter, "Speech preferences unavailable: {error}")
            }
            Self::Recognition(error) => error.fmt(formatter),
            Self::Local(error) => match error.as_string() {
                Some(message) => write!(formatter, "Local speech failed: {message}"),
                None => write!(formatter, "Local speech failed: {error:?}"),
            },
            Self::Cancelled => formatter.write_str("Speech operation cancelled"),
            Self::PlaybackFailed => formatter.write_str("Browser speech playback failed"),
            Self::AudioPlayback(error) => write!(formatter, "Audio playback failed: {error:?}"),
            Self::RecordedPlayback(error) => {
                write!(formatter, "Recorded speech playback failed: {error}")
            }
            Self::InvalidText => formatter.write_str("No valid Mandarin text to pronounce"),
            Self::BrowserUnavailable => {
                formatter.write_str("Browser speech synthesis is unavailable")
            }
            Self::Browser(error) => write!(formatter, "Browser speech synthesis failed: {error:?}"),
        }
    }
}

impl From<JsValue> for SpeechError {
    fn from(error: JsValue) -> Self {
        Self::Browser(error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MicrophoneStatus {
    Starting,
    Recording(Option<f32>),
    Processing,
}

pub const E2E_SETTINGS_KEY: &str = "zipeek.e2e.settings.v1";
pub const E2E_SPEECH_EVENTS_KEY: &str = "zipeek.e2e.speech.events.v1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpeechMode {
    #[default]
    Browser,
    Silent,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct E2eSettings {
    speech: Option<String>,
}

pub fn speech_mode(settings: Option<&str>, e2e_build: bool) -> SpeechMode {
    if !e2e_build {
        return SpeechMode::Browser;
    }
    let parsed = settings.and_then(|value| serde_json::from_str::<E2eSettings>(value).ok());
    match parsed.and_then(|settings| settings.speech) {
        Some(value) if value == "silent" => SpeechMode::Silent,
        _ => SpeechMode::Browser,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
enum SpeechEvent {
    Speak { text: String, language: String },
    Cancel,
}

#[derive(Clone)]
pub struct SpeechService {
    window: Window,
    preferences: PreferencesService,
    recognition: Rc<RefCell<Option<BrowserRecognition>>>,
    recognition_generation: Rc<Cell<u64>>,
    browser: BrowserSpeechService,
    local: LocalSpeechService,
    recorded: RecordedSpeechService,
    audio_player: AudioPlayer,
    clock: PerformanceClock,
    mode: SpeechMode,
    notifications: SpeechNotifications,
    state: Rc<SpeechState>,
}

impl fmt::Debug for SpeechService {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SpeechService")
            .field("mode", &self.mode)
            .finish_non_exhaustive()
    }
}

impl SpeechService {
    pub async fn maintain_tts_cache(
        &self,
        action: local_speech::CacheAction,
    ) -> Result<local_speech::CacheStatus, local_speech::CacheFailure> {
        local_speech::maintain_tts_cache(action).await
    }

    pub fn new(
        window: Window,
        clock: PerformanceClock,
        mode: SpeechMode,
        notifications: SpeechNotifications,
        preferences: PreferencesService,
    ) -> Self {
        let browser = BrowserSpeechService::new(&window);
        let recorded = RecordedSpeechService::new(&window);
        Self {
            window,
            preferences,
            recognition: Rc::default(),
            recognition_generation: Rc::default(),
            browser,
            local: LocalSpeechService,
            recorded,
            audio_player: AudioPlayer::default(),
            clock,
            mode,
            notifications,
            state: Rc::new(SpeechState::default()),
        }
    }

    fn record(&self, event: SpeechEvent) {
        if let Some(storage) = self.window.session_storage().ok().flatten() {
            let mut events = storage
                .get_item(E2E_SPEECH_EVENTS_KEY)
                .ok()
                .flatten()
                .and_then(|value| serde_json::from_str::<Vec<SpeechEvent>>(&value).ok())
                .unwrap_or_default();
            events.push(event);
            if let Ok(serialized) = serde_json::to_string(&events) {
                let _ = storage.set_item(E2E_SPEECH_EVENTS_KEY, &serialized);
            }
        }
    }

    pub async fn search_recordings(
        &self,
        dictionary: &WordQueryService,
        query: &str,
        page: usize,
    ) -> Result<RecordingSearchPage, String> {
        let english_matches = if query.chars().any(|c| c.is_ascii_alphabetic())
            && query
                .chars()
                .all(|c| c.is_ascii_alphabetic() || c.is_ascii_punctuation() || c.is_whitespace())
        {
            dictionary
                .english_recording_spellings(query)
                .await
                .map_err(|error| error.to_string())?
        } else {
            Default::default()
        };
        let page = self.recorded.search(query, &english_matches, page).await?;
        let keys = page
            .assets
            .iter()
            .filter(|asset| !asset.is_syllable())
            .map(RecordingAsset::key)
            .collect::<Vec<_>>();
        let words = dictionary
            .by_simplified(&keys)
            .await
            .map_err(|error| error.to_string())?;
        Ok(RecordingSearchPage::with_glosses(page, &words))
    }

    pub async fn recording_blob(&self, asset: &RecordingAsset) -> Result<Blob, String> {
        self.recorded.exact_blob(asset).await
    }

    pub async fn recorded_audio_status(&self) -> Result<RecordedAudioStatus, String> {
        self.recorded.status().await
    }

    pub async fn require_waveform(&self) -> Result<(), SpeechError> {
        self.preferences
            .read_checked()
            .map_err(SpeechError::Preferences)?;
        let local = self.local.synthesis_ready().await;
        SpeechOperation::Waveform
            .select(
                SpeechProvider::Local,
                SpeechAvailability {
                    browser: self.browser.available("zh-CN"),
                    local,
                },
            )
            .map(|_| ())
            .map_err(SpeechError::NoProvider)
    }

    pub async fn stt_provider(
        &self,
        operation: SpeechOperation,
    ) -> Result<SpeechProvider, SpeechError> {
        let preferences = self
            .preferences
            .read_checked()
            .map_err(SpeechError::Preferences)?;
        let browser = browser_stt::available(&self.window);
        let preferred = preferences.stt_provider.into();
        if preferred == SpeechProvider::Browser && browser && operation.browser_supported() {
            return Ok(SpeechProvider::Browser);
        }
        let local = if local_speech::allowed() {
            match local_speech::service_capabilities().await {
                Ok(capabilities) => capabilities.recognition,
                Err(error) => {
                    log::debug!("Local STT availability check failed: {error:?}");
                    false
                }
            }
        } else {
            false
        };
        operation
            .select(preferred, SpeechAvailability { browser, local })
            .map_err(SpeechError::NoProvider)
    }

    async fn browser_recognition(&self, request: u64) -> Result<String, SpeechError> {
        let (sender, receiver) = oneshot::channel();
        let recognition = BrowserRecognition::start(&self.window, "zh-CN", sender)
            .map_err(SpeechError::Recognition)?;
        *self.recognition.borrow_mut() = Some(recognition);
        let result = receiver.await.unwrap_or(Err(RecognitionError::Cancelled));
        if self.recognition_generation.get() != request {
            return Err(SpeechError::Recognition(RecognitionError::Cancelled));
        }
        self.recognition.borrow_mut().take();
        result.map_err(SpeechError::Recognition)
    }

    pub fn microphone_status(&self) -> MicrophoneStatus {
        if local_speech::microphone_processing() {
            MicrophoneStatus::Processing
        } else if local_speech::microphone_recording() {
            MicrophoneStatus::Recording(local_speech::microphone_level())
        } else {
            MicrophoneStatus::Starting
        }
    }

    pub fn finish_microphone_recording(&self) -> bool {
        local_speech::finish_microphone_recording()
    }

    pub async fn recognize_microphone(
        &self,
        provider: SpeechProvider,
        on_provider: impl Fn(SpeechProvider),
    ) -> Result<String, SpeechError> {
        let request = self.recognition_generation.get().wrapping_add(1);
        self.recognition_generation.set(request);
        self.recognition.borrow_mut().take();
        on_provider(provider);
        let result = match provider {
            SpeechProvider::Local => local_speech::transcribe_microphone()
                .await
                .map_err(SpeechError::Local),
            SpeechProvider::Browser => self.browser_recognition(request).await,
        };
        if self.recognition_generation.get() != request {
            return Err(SpeechError::Recognition(RecognitionError::Cancelled));
        }
        let result = match result {
            Err(
                error @ SpeechError::Recognition(
                    RecognitionError::Unavailable | RecognitionError::Failed(_),
                ),
            ) if local_speech::allowed() => {
                let local_available = local_speech::service_capabilities()
                    .await
                    .is_ok_and(|capabilities| capabilities.recognition);
                if self.recognition_generation.get() != request {
                    return Err(SpeechError::Cancelled);
                }
                if local_available {
                    log::debug!("Browser recognition could not start; trying local recognition");
                    on_provider(SpeechProvider::Local);
                    local_speech::transcribe_microphone()
                        .await
                        .map_err(SpeechError::Local)
                } else {
                    Err(error)
                }
            }
            result => result,
        };
        if self.recognition_generation.get() != request {
            return Err(SpeechError::Cancelled);
        }
        result
    }

    pub fn cancel(&self) -> Result<(), SpeechError> {
        self.recognition_generation
            .set(self.recognition_generation.get().wrapping_add(1));
        self.recognition.borrow_mut().take();
        self.state.next_request();
        self.audio_player.cancel();
        if self.mode == SpeechMode::Silent {
            self.record(SpeechEvent::Cancel);
            return Ok(());
        }
        self.local.cancel();
        self.browser.cancel();
        Ok(())
    }
}

impl PartialEq for SpeechService {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.state, &other.state)
    }
}

impl Error for SpeechError {}
