use super::{SpeechOperation, TtsProvider};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PronunciationRequirement {
    Playback,
    PreferWaveform,
    Waveform,
    ContinuousReference,
}

impl PronunciationRequirement {
    pub const fn operation(self) -> SpeechOperation {
        match self {
            Self::Playback | Self::PreferWaveform => SpeechOperation::Playback,
            Self::Waveform | Self::ContinuousReference => SpeechOperation::Waveform,
        }
    }

    pub const fn accepts_browser(self) -> bool {
        matches!(self, Self::Playback | Self::PreferWaveform)
    }

    pub const fn prepares_waveform(self) -> bool {
        !matches!(self, Self::Playback)
    }

    pub const fn accepts_audio(self, clip_count: usize, has_waveform: bool) -> bool {
        clip_count > 0
            && match self {
                Self::Waveform => has_waveform,
                Self::ContinuousReference => clip_count == 1,
                _ => true,
            }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PronunciationSource {
    Browser,
    Local,
    Recorded,
}

impl PronunciationSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Browser => "browser",
            Self::Local => "local",
            Self::Recorded => "recorded",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PronunciationRequest {
    text: String,
    language: String,
    reading: Option<String>,
}

impl PronunciationRequest {
    pub fn new(text: &str, language: &str, reading: Option<&str>) -> Option<Self> {
        if text.trim().is_empty() || text.chars().count() > 128 {
            return None;
        }
        Some(Self {
            text: text.to_owned(),
            language: language.to_owned(),
            reading: reading.map(str::to_owned),
        })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn reading(&self) -> Option<&str> {
        self.reading.as_deref()
    }
}

#[derive(Clone, Default)]
pub struct PronunciationPlan(Vec<PronunciationSource>);

impl PronunciationPlan {
    pub fn take_first(&mut self) -> Option<PronunciationSource> {
        if self.0.is_empty() {
            None
        } else {
            Some(self.0.remove(0))
        }
    }

    pub fn first(&self) -> Option<PronunciationSource> {
        self.0.first().copied()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PronunciationRetry {
    recorded_after_ms: f64,
}

impl PronunciationRetry {
    pub fn plan(
        self,
        preferred: TtsProvider,
        language: &str,
        browser_available: bool,
        local_available: bool,
        now_ms: f64,
    ) -> PronunciationPlan {
        let mandarin = language == "zh-CN";
        let local = mandarin && local_available;
        let recorded = mandarin && now_ms >= self.recorded_after_ms;
        PronunciationPlan(
            preferred
                .fallback_order()
                .into_iter()
                .filter_map(|provider| match provider {
                    TtsProvider::Browser if browser_available => Some(PronunciationSource::Browser),
                    TtsProvider::Local if local => Some(PronunciationSource::Local),
                    TtsProvider::Recorded if recorded => Some(PronunciationSource::Recorded),
                    _ => None,
                })
                .collect(),
        )
    }

    pub fn failed(&mut self, source: PronunciationSource, now_ms: f64) {
        match source {
            PronunciationSource::Recorded => self.recorded_after_ms = now_ms + 30_000.0,
            PronunciationSource::Local => {}
            PronunciationSource::Browser => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_retries_local_on_next_request_after_recovery() {
        let mut retry = PronunciationRetry::default();
        retry.failed(PronunciationSource::Local, 1.0);
        let mut unavailable = retry.plan(TtsProvider::Automatic, "zh-CN", true, false, 2.0);
        assert_eq!(
            unavailable.take_first(),
            Some(PronunciationSource::Recorded)
        );
        let mut recovered = retry.plan(TtsProvider::Automatic, "zh-CN", true, true, 3.0);
        assert_eq!(recovered.take_first(), Some(PronunciationSource::Local));
        assert_eq!(recovered.take_first(), Some(PronunciationSource::Recorded));
        assert_eq!(recovered.take_first(), Some(PronunciationSource::Browser));
    }

    #[test]
    fn requirements_distinguish_playback_waveforms_and_reference() {
        use PronunciationRequirement::*;
        assert!(Playback.accepts_browser());
        assert!(PreferWaveform.accepts_browser());
        assert!(!Waveform.accepts_browser());
        assert!(!ContinuousReference.accepts_browser());
        assert!(Waveform.accepts_audio(2, true));
        assert!(!Waveform.accepts_audio(1, false));
        assert!(!ContinuousReference.accepts_audio(2, true));
        assert!(ContinuousReference.accepts_audio(1, false));
    }
}
