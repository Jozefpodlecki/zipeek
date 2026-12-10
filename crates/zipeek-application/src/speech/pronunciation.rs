use super::TtsProvider;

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
    local_after_ms: f64,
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
        let local = mandarin && local_available && now_ms >= self.local_after_ms;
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
            PronunciationSource::Local => self.local_after_ms = now_ms + 60_000.0,
            PronunciationSource::Browser => {}
        }
    }

    pub fn local_succeeded(&mut self) {
        self.local_after_ms = 0.0;
    }
}
