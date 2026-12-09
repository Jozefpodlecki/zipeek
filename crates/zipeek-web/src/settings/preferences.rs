use crate::platform::image_generation::DEFAULT_URL;
use crate::platform::image_generation::validate_api_url;
use crate::platform::storage::StorageGeneration;
use crate::speech::{SttProvider, TtsProvider};

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use web_sys::Storage;
use zipeek_exercises::practice_draft::HskBand;

use crate::appearance::AppearanceSettings;
use crate::appearance::CharacterSize;
use crate::appearance::Density;
use crate::appearance::HanziFont;
use crate::appearance::Preset;

pub const KEY: &str = "zipeek.preferences.v1";

/// Persistent default for NEW dictionary Practice sessions. Existing sessions own their snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HskPreferences {
    /// 2 = HSK 2.0, 3 = HSK 3.0, 0 = Mixed.
    pub standard: u8,
    pub bands: Vec<(u8, u8)>,
}

impl Default for HskPreferences {
    fn default() -> Self {
        Self {
            standard: 3,
            bands: vec![(3, 1)],
        }
    }
}

impl HskPreferences {
    pub fn selected_bands(&self) -> BTreeSet<HskBand> {
        self.bands
            .iter()
            .filter_map(|&(system, level)| HskBand::new(system, level).ok())
            .filter(|band| self.standard == 0 || band.system == self.standard)
            .collect()
    }

    pub fn normalized(mut self) -> Self {
        if !matches!(self.standard, 0 | 2 | 3) {
            return Self::default();
        }
        let bands = self.selected_bands();
        self.bands = bands.iter().map(|band| (band.system, band.level)).collect();
        if self.bands.is_empty() {
            let system = if self.standard == 2 { 2 } else { 3 };
            self.bands.push((system, 1));
        }
        self
    }

    pub fn select_standard(&mut self, standard: u8) {
        if !matches!(standard, 0 | 2 | 3) {
            return;
        }
        self.standard = standard;
        *self = self.clone().normalized();
    }

    pub fn toggle(&mut self, band: HskBand) {
        let key = (band.system, band.level);
        if self.standard != 0 && band.system != self.standard {
            return;
        }
        if self.bands.contains(&key) {
            // Do not leave the preference with no levels.
            if self.selected_bands().len() == 1 {
                return;
            }
            self.bands.retain(|value| *value != key);
        } else {
            self.bands.push(key);
        }
        *self = self.clone().normalized();
    }
}

/// Playback speed for Hanzi Writer guides, stroke replay, and assistance.
/// This affects presentation only, not handwriting recognition or assessment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HanziAnimationSpeed {
    Slow,
    #[default]
    Normal,
    Fast,
    VeryFast,
}

impl HanziAnimationSpeed {
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Slow, "Slow"),
        (Self::Normal, "Normal"),
        (Self::Fast, "Fast"),
        (Self::VeryFast, "Very fast"),
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Slow => "slow",
            Self::Normal => "normal",
            Self::Fast => "fast",
            Self::VeryFast => "very_fast",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(speed, _)| speed.key() == key)
            .map(|(speed, _)| *speed)
    }

    /// One stroke's full replay interval, including the short pause between strokes.
    pub const fn stroke_interval_ms(self) -> usize {
        match self {
            Self::Slow => 1200,
            Self::Normal => 850,
            Self::Fast => 600,
            Self::VeryFast => 425,
        }
    }

    pub const fn reveal_duration_ms(self) -> usize {
        match self {
            Self::Slow => 1059,
            Self::Normal => 750,
            Self::Fast => 529,
            Self::VeryFast => 375,
        }
    }

    pub const fn direction_duration_ms(self) -> usize {
        self.stroke_interval_ms() * 2
    }

    pub const fn pulse_duration_ms(self) -> usize {
        self.stroke_interval_ms() * 1500 / 850
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExerciseHanziSize {
    Small,
    #[default]
    Normal,
    Large,
    ExtraLarge,
}

impl ExerciseHanziSize {
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Small, "Small"),
        (Self::Normal, "Normal"),
        (Self::Large, "Large"),
        (Self::ExtraLarge, "Extra large"),
    ];
    pub const fn tile_class(self) -> &'static str {
        match self {
            Self::Small => "text-lg",
            Self::Normal => "text-2xl",
            Self::Large => "text-3xl",
            Self::ExtraLarge => "text-4xl",
        }
    }
    pub const fn prompt_class(self) -> &'static str {
        match self {
            Self::Small => "text-xl",
            Self::Normal => "text-3xl",
            Self::Large => "text-4xl",
            Self::ExtraLarge => "text-5xl",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExerciseHanziSpacing {
    #[default]
    Normal,
    Relaxed,
    Wide,
    ExtraWide,
}

impl ExerciseHanziSpacing {
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Normal, "Normal"),
        (Self::Relaxed, "Relaxed"),
        (Self::Wide, "Wide"),
        (Self::ExtraWide, "Extra wide"),
    ];
    pub const fn class(self) -> &'static str {
        match self {
            Self::Normal => "tracking-normal",
            Self::Relaxed => "tracking-[0.05em]",
            Self::Wide => "tracking-[0.10em]",
            Self::ExtraWide => "tracking-[0.18em]",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExerciseTypography {
    pub size: ExerciseHanziSize,
    pub spacing: ExerciseHanziSpacing,
}

impl ExerciseTypography {
    pub fn prompt(self) -> yew::prelude::Classes {
        yew::classes!(
            self.size.prompt_class(),
            self.spacing.class(),
            "leading-relaxed"
        )
    }
    pub fn tile(self) -> yew::prelude::Classes {
        yew::classes!(
            self.size.tile_class(),
            self.spacing.class(),
            "leading-relaxed"
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewFocus {
    #[default]
    All,
    Practice,
    Recognition,
}

impl ReviewFocus {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::All, "All evidence"),
        (Self::Practice, "Mistakes and practice"),
        (Self::Recognition, "Recognition and retention"),
    ];

    pub const fn includes_practice(self) -> bool {
        matches!(self, Self::All | Self::Practice)
    }

    pub const fn includes_recognition(self) -> bool {
        matches!(self, Self::All | Self::Recognition)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceSubmission {
    #[default]
    OnCompletion,
    Incremental,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub tts_provider: TtsProvider,
    pub stt_provider: SttProvider,
    pub preset: String,
    pub density: String,
    pub dark: bool,
    pub font: String,
    pub character_size: String,
    pub exercise_hanzi_size: ExerciseHanziSize,
    pub exercise_hanzi_spacing: ExerciseHanziSpacing,
    pub ambient_practice_vocabulary: bool,
    pub matching_mistake_tolerance: u8,
    pub recognition_policy: zipeek_pedagogy::RecognitionPolicy,
    pub evidence_submission: EvidenceSubmission,
    pub hanzi_animation_speed: HanziAnimationSpeed,
    pub learning_history_enabled: bool,
    pub review_focus: ReviewFocus,
    pub hidden_drawer_items: Vec<String>,
    pub drawer_order: Vec<crate::app::DrawerDestination>,
    pub hsk_defaults: HskPreferences,
    pub learning_target: Option<(u8, u8)>,
    pub image_server_url: Option<String>,
    pub ai_url: String,
    pub ai_model: String,
    pub ai_external_url: String,
    pub ai_external_model: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            tts_provider: Default::default(),
            stt_provider: Default::default(),
            preset: "lavender".to_owned(),
            density: "grid".to_owned(),
            dark: true,
            font: "system".to_owned(),
            character_size: "normal".to_owned(),
            exercise_hanzi_size: ExerciseHanziSize::default(),
            exercise_hanzi_spacing: ExerciseHanziSpacing::default(),
            ambient_practice_vocabulary: true,
            matching_mistake_tolerance: 0,
            recognition_policy: Default::default(),
            evidence_submission: EvidenceSubmission::default(),
            hanzi_animation_speed: HanziAnimationSpeed::Normal,
            learning_history_enabled: false,
            review_focus: ReviewFocus::default(),
            hidden_drawer_items: Vec::new(),
            drawer_order: Vec::new(),
            hsk_defaults: HskPreferences::default(),
            learning_target: None,
            image_server_url: None,
            ai_url: "http://127.0.0.1:1234/v1/".to_owned(),
            ai_model: String::new(),
            ai_external_url: String::new(),
            ai_external_model: String::new(),
        }
    }
}

impl Preferences {
    pub fn exercise_typography(&self) -> ExerciseTypography {
        ExerciseTypography {
            size: self.exercise_hanzi_size,
            spacing: self.exercise_hanzi_spacing,
        }
    }

    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreferencesStore {
    storage: Storage,
    generation: Option<StorageGeneration>,
}

impl PreferencesStore {
    pub fn new(storage: &Storage, generation: Option<StorageGeneration>) -> Self {
        Self {
            storage: storage.clone(),
            generation,
        }
    }

    pub fn read(&self) -> Preferences {
        match self.storage.get_item(KEY) {
            Ok(Some(raw)) => match Preferences::parse(&raw) {
                Ok(settings) => settings,
                Err(error) => {
                    log::warn!("Invalid preferences JSON, using defaults: {error}");
                    Preferences::default()
                }
            },
            Ok(None) => Preferences::default(),
            Err(error) => {
                log::warn!("Cannot read browser preferences: {error:?}");
                Preferences::default()
            }
        }
    }

    pub fn read_checked(&self) -> Result<Preferences, String> {
        self.ensure_current()?;
        match self.storage.get_item(KEY) {
            Ok(Some(raw)) => {
                Preferences::parse(&raw).map_err(|error| format!("Invalid preferences: {error}"))
            }
            Ok(None) => Ok(Preferences::default()),
            Err(error) => Err(format!("Cannot read preferences: {error:?}")),
        }
    }

    pub fn ensure_initialized(&self) -> Result<(), String> {
        self.ensure_current()?;
        match self.storage.get_item(KEY) {
            Ok(Some(_)) => Ok(()),
            Ok(None) => self.write(&Preferences::default()),
            Err(error) => Err(format!("Cannot read preferences: {error:?}")),
        }
    }

    pub fn update(&self, change: impl FnOnce(&mut Preferences)) -> Result<(), String> {
        let mut settings = self.read_checked()?;
        change(&mut settings);
        self.write(&settings)
    }

    fn ensure_current(&self) -> Result<(), String> {
        if let Some(generation) = &self.generation {
            generation
                .ensure_current()
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    fn write(&self, settings: &Preferences) -> Result<(), String> {
        self.ensure_current()?;
        let json = serde_json::to_string(settings)
            .map_err(|error| format!("Cannot serialize preferences: {error}"))?;
        self.storage
            .set_item(KEY, &json)
            .map_err(|error| format!("Cannot save preferences: {error:?}"))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreferencesService(PreferencesStore);

impl PreferencesService {
    pub fn ensure_current(&self) -> Result<(), String> {
        self.0.ensure_current()
    }

    pub fn new(store: PreferencesStore) -> Self {
        Self(store)
    }

    pub fn read(&self) -> Preferences {
        self.0.read()
    }

    pub fn read_checked(&self) -> Result<Preferences, String> {
        self.0.read_checked()
    }

    pub fn ensure_initialized(&self) -> Result<(), String> {
        self.0.ensure_initialized()
    }

    pub fn update(&self, change: impl FnOnce(&mut Preferences)) -> Result<(), String> {
        self.0.update(change)
    }

    pub fn appearance(&self) -> AppearanceSettings {
        let settings = self.read();
        AppearanceSettings {
            preset: Preset::parse(&settings.preset).unwrap_or(Preset::Lavender),
            density: Density::parse(&settings.density).unwrap_or(Density::Grid),
            font: HanziFont::from_key(&settings.font),
            character_size: CharacterSize::from_key(&settings.character_size),
        }
    }

    pub fn recording_enabled(&self) -> Result<bool, String> {
        Ok(self.read_checked()?.learning_history_enabled)
    }

    pub fn set_recording_enabled(&self, enabled: bool) -> Result<(), String> {
        self.update(|settings| settings.learning_history_enabled = enabled)
    }

    pub fn set_evidence_submission(&self, value: EvidenceSubmission) -> Result<(), String> {
        self.update(|settings| settings.evidence_submission = value)
    }

    pub fn set_recognition_policy(&self, policy: zipeek_pedagogy::RecognitionPolicy) -> Result<(), String> {
        if !policy.valid() {
            return Err("Invalid recognition policy".to_owned());
        }
        self.update(|settings| settings.recognition_policy = policy)
    }

    pub fn matching_mistake_tolerance(&self) -> u8 {
        self.read().matching_mistake_tolerance.min(2)
    }

    pub fn set_matching_mistake_tolerance(&self, tolerance: u8) -> Result<(), String> {
        if tolerance > 2 {
            return Err("Matching mistake tolerance must be between 0 and 2".to_owned());
        }
        self.update(|settings| settings.matching_mistake_tolerance = tolerance)
    }

    pub fn hanzi_animation_speed(&self) -> HanziAnimationSpeed {
        self.read().hanzi_animation_speed
    }

    pub fn set_hanzi_animation_speed(&self, speed: HanziAnimationSpeed) -> Result<(), String> {
        self.update(|settings| settings.hanzi_animation_speed = speed)
    }

    pub fn image_server_url(&self) -> String {
        self.read()
            .image_server_url
            .unwrap_or_else(|| DEFAULT_URL.to_owned())
    }

    pub fn set_image_server_url(&self, url: &str) -> Result<(), String> {
        let url = validate_api_url(url).map_err(str::to_owned)?;
        self.update(|settings| {
            settings.image_server_url = Some(url.to_owned());
        })
    }

    pub fn reset_image_server_url(&self) -> Result<(), String> {
        self.update(|settings| settings.image_server_url = None)
    }
}
