use crate::services::image_generation::DEFAULT_URL;
use crate::services::image_generation::validate_api_url;

use std::collections::BTreeSet;
use zipeek_exercises::practice_draft::HskBand;
use serde::{Deserialize, Serialize};
use web_sys::Storage;

use crate::{appearance::{AppearanceSettings, Density, Preset}, font_preference::{CharacterSize, HanziFont}};

pub(crate) const KEY: &str = "zipeek.preferences.v1";

/// Persistent default for NEW dictionary Practice sessions. Existing sessions own their snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct HskPreferences {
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
    pub fn selected_bands(
        &self,
    ) -> BTreeSet<HskBand> {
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
pub(crate) enum HanziAnimationSpeed {
    Slow,
    #[default]
    Normal,
    Fast,
    VeryFast,
}

impl HanziAnimationSpeed {
    pub(crate) const ALL: [(Self, &'static str); 4] = [
        (Self::Slow, "Slow"),
        (Self::Normal, "Normal"),
        (Self::Fast, "Fast"),
        (Self::VeryFast, "Very fast"),
    ];

    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Slow => "slow",
            Self::Normal => "normal",
            Self::Fast => "fast",
            Self::VeryFast => "very_fast",
        }
    }

    pub(crate) fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().find(|(speed, _)| speed.key() == key).map(|(speed, _)| *speed)
    }

    /// One stroke's full replay interval, including the short pause between strokes.
    pub(crate) const fn stroke_interval_ms(self) -> usize {
        match self {
            Self::Slow => 1200,
            Self::Normal => 850,
            Self::Fast => 600,
            Self::VeryFast => 425,
        }
    }

    pub(crate) const fn reveal_duration_ms(self) -> usize {
        match self {
            Self::Slow => 1059,
            Self::Normal => 750,
            Self::Fast => 529,
            Self::VeryFast => 375,
        }
    }

    pub(crate) const fn direction_duration_ms(self) -> usize {
        self.stroke_interval_ms() * 2
    }

    pub(crate) const fn pulse_duration_ms(self) -> usize {
        self.stroke_interval_ms() * 1500 / 850
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ExerciseHanziSize {
    Small,
    #[default]
    Normal,
    Large,
    ExtraLarge,
}

impl ExerciseHanziSize {
    pub(crate) const ALL: [(Self, &'static str); 4] = [(Self::Small, "Small"), (Self::Normal, "Normal"), (Self::Large, "Large"), (Self::ExtraLarge, "Extra large")];
    pub(crate) const fn tile_class(self) -> &'static str {
        match self { Self::Small => "text-lg", Self::Normal => "text-2xl", Self::Large => "text-3xl", Self::ExtraLarge => "text-4xl" }
    }
    pub(crate) const fn prompt_class(self) -> &'static str {
        match self { Self::Small => "text-xl", Self::Normal => "text-3xl", Self::Large => "text-4xl", Self::ExtraLarge => "text-5xl" }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ExerciseHanziSpacing {
    #[default]
    Normal,
    Relaxed,
    Wide,
    ExtraWide,
}

impl ExerciseHanziSpacing {
    pub(crate) const ALL: [(Self, &'static str); 4] = [(Self::Normal, "Normal"), (Self::Relaxed, "Relaxed"), (Self::Wide, "Wide"), (Self::ExtraWide, "Extra wide")];
    pub(crate) const fn class(self) -> &'static str {
        match self { Self::Normal => "tracking-normal", Self::Relaxed => "tracking-[0.05em]", Self::Wide => "tracking-[0.10em]", Self::ExtraWide => "tracking-[0.18em]" }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ExerciseTypography {
    pub size: ExerciseHanziSize,
    pub spacing: ExerciseHanziSpacing,
}

impl ExerciseTypography {
    pub(crate) fn prompt(self) -> yew::prelude::Classes {
        yew::classes!(self.size.prompt_class(), self.spacing.class(), "leading-relaxed")
    }
    pub(crate) fn tile(self) -> yew::prelude::Classes {
        yew::classes!(self.size.tile_class(), self.spacing.class(), "leading-relaxed")
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ReviewFocus {
    #[default]
    All,
    Practice,
    Recognition,
}

impl ReviewFocus {
    pub(crate) const ALL: [(Self, &'static str); 3] = [
        (Self::All, "All evidence"),
        (Self::Practice, "Mistakes and practice"),
        (Self::Recognition, "Recognition and retention"),
    ];

    pub(crate) const fn includes_practice(self) -> bool {
        matches!(self, Self::All | Self::Practice)
    }

    pub(crate) const fn includes_recognition(self) -> bool {
        matches!(self, Self::All | Self::Recognition)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    pub preset: String,
    pub density: String,
    pub dark: bool,
    pub font: String,
    pub character_size: String,
    pub exercise_hanzi_size: ExerciseHanziSize,
    pub exercise_hanzi_spacing: ExerciseHanziSpacing,
    pub ambient_practice_vocabulary: bool,
    pub matching_autoplay: bool,
    pub matching_mistake_tolerance: u8,
    pub hanzi_animation_speed: HanziAnimationSpeed,
    pub learning_history_enabled: bool,
    pub review_focus: ReviewFocus,
    pub hidden_drawer_items: Vec<String>,
    pub hsk_defaults: HskPreferences,
    pub image_server_url: Option<String>,
    pub ai_url: String,
    pub ai_model: String,
    pub ai_external_url: String,
    pub ai_external_model: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            preset: "lavender".to_owned(),
            density: "grid".to_owned(),
            dark: true,
            font: "system".to_owned(),
            character_size: "normal".to_owned(),
            exercise_hanzi_size: ExerciseHanziSize::default(),
            exercise_hanzi_spacing: ExerciseHanziSpacing::default(),
            ambient_practice_vocabulary: false,
            matching_autoplay: false,
            matching_mistake_tolerance: 0,
            hanzi_animation_speed: HanziAnimationSpeed::Normal,
            learning_history_enabled: false,
            review_focus: ReviewFocus::default(),
            hidden_drawer_items: Vec::new(),
            hsk_defaults: HskPreferences::default(),
            image_server_url: None,
            ai_url: "http://127.0.0.1:1234/v1/".to_owned(),
            ai_model: String::new(),
            ai_external_url: String::new(),
            ai_external_model: String::new(),
        }
    }
}

impl Preferences {
    pub(crate) fn exercise_typography(&self) -> ExerciseTypography {
        ExerciseTypography { size: self.exercise_hanzi_size, spacing: self.exercise_hanzi_spacing }
    }

    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PreferencesStore {
    storage: Storage,
}

impl PreferencesStore {
    pub fn new(storage: &Storage) -> Self {
        Self { storage: storage.clone() }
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
        match self.storage.get_item(KEY) {
            Ok(Some(raw)) => {
                Preferences::parse(&raw).map_err(|error| format!("Invalid preferences: {error}"))
            }
            Ok(None) => Ok(Preferences::default()),
            Err(error) => Err(format!("Cannot read preferences: {error:?}")),
        }
    }

    pub fn ensure_initialized(&self) -> Result<(), String> {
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

    fn write(&self, settings: &Preferences) -> Result<(), String> {
        let json = serde_json::to_string(settings)
            .map_err(|error| format!("Cannot serialize preferences: {error}"))?;
        self.storage
            .set_item(KEY, &json)
            .map_err(|error| format!("Cannot save preferences: {error:?}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_preferences_choose_lavender() {
        let preferences = Preferences::default();
        assert_eq!(preferences.preset, "lavender");
        assert!(preferences.dark);
        assert!(!preferences.learning_history_enabled);
        assert_eq!(preferences.hsk_defaults, HskPreferences::default());
    }

    #[test]
    fn settings_round_trip_as_one_json_document() {
        let preferences = Preferences {
            preset: "maple".into(),
            matching_autoplay: true,
            exercise_hanzi_size: ExerciseHanziSize::ExtraLarge,
            exercise_hanzi_spacing: ExerciseHanziSpacing::Wide,
            review_focus: ReviewFocus::Recognition,
            learning_history_enabled: true,
            image_server_url: Some("http://localhost:1431".into()),
            ..Preferences::default()
        };
        let serialized = serde_json::to_string(&preferences).unwrap();
        assert_eq!(Preferences::parse(&serialized).unwrap(), preferences);
    }

    #[test]
    fn missing_fields_receive_defaults() {
        let preferences = Preferences::parse(r#"{"preset":"jade"}"#).unwrap();
        assert_eq!(preferences.preset, "jade");
        assert_eq!(preferences.font, "system");
        assert_eq!(preferences.character_size, "normal");
        assert!(!preferences.learning_history_enabled);
    }

    #[test]
    fn recording_consent_round_trips_with_other_settings() {
        let mut settings = Preferences::default();
        settings.preset = "jade".into();
        settings.learning_history_enabled = true;
        let encoded = serde_json::to_string(&settings).unwrap();
        let decoded = Preferences::parse(&encoded).unwrap();
        assert_eq!(decoded.preset, "jade");
        assert!(decoded.learning_history_enabled);
    }

    #[test]
    fn hidden_drawer_items_round_trip() {
        let mut preferences = Preferences::default();
        preferences.hidden_drawer_items = vec!["/games".into(), "/record".into()];
        let json = serde_json::to_string(&preferences).unwrap();
        assert_eq!(Preferences::parse(&json).unwrap(), preferences);
    }

    #[test]
    fn malformed_settings_are_not_accepted() {
        assert!(Preferences::parse("not-json").is_err());
    }
}

#[cfg(test)]
mod hsk_tests {
    use super::*;
    use zipeek_exercises::practice_draft::HskBand;
    #[test]
    fn mixed_preserves_two_standards_and_rejects_empty_selection() {
        let mut choice = HskPreferences::default();
        choice.select_standard(0);
        choice.toggle(HskBand::new(2, 5).unwrap());
        assert_eq!(choice.selected_bands().len(), 2);
        choice.select_standard(2);
        assert_eq!(choice.selected_bands().len(), 1);
        choice.toggle(HskBand::new(2, 5).unwrap());
        assert_eq!(choice.selected_bands().len(), 1);
    }
    #[test]
    fn hsk_defaults_round_trip_through_existing_preferences() {
        let mut preferences = Preferences::default();
        preferences.hsk_defaults.select_standard(3);
        preferences.hsk_defaults.toggle(HskBand::new(3, 6).unwrap());
        let restored = Preferences::parse(&serde_json::to_string(&preferences).unwrap()).unwrap();
        assert!(
            restored
                .hsk_defaults
                .selected_bands()
                .contains(&HskBand::new(3, 6).unwrap())
        );
        assert_eq!(restored.hsk_defaults.standard, 3);
    }

    #[test]
    fn corrupted_preferences_recover_to_valid_selection() {
        let prefs = HskPreferences {
            standard: 7,
            bands: vec![(9, 9)],
        }
        .normalized();
        assert_eq!(prefs, HskPreferences::default());
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PreferencesService(PreferencesStore);

impl PreferencesService {
    pub(crate) fn new(store: PreferencesStore) -> Self {
        Self(store)
    }

    pub(crate) fn read(&self) -> Preferences {
        self.0.read()
    }

    pub(crate) fn read_checked(&self) -> Result<Preferences, String> {
        self.0.read_checked()
    }

    pub(crate) fn ensure_initialized(&self) -> Result<(), String> {
        self.0.ensure_initialized()
    }

    pub(crate) fn update(&self, change: impl FnOnce(&mut Preferences)) -> Result<(), String> {
        self.0.update(change)
    }

    pub(crate) fn appearance(&self) -> AppearanceSettings {
        let settings = self.read();
        AppearanceSettings {
            preset: Preset::parse(&settings.preset).unwrap_or(Preset::Lavender),
            density: Density::parse(&settings.density).unwrap_or(Density::Grid),
            font: HanziFont::from_key(&settings.font),
            character_size: CharacterSize::from_key(&settings.character_size),
        }
    }


    pub(crate) fn recording_enabled(&self) -> Result<bool, String> {
        Ok(self.read_checked()?.learning_history_enabled)
    }

    pub(crate) fn set_recording_enabled(&self, enabled: bool) -> Result<(), String> {
        self.update(|settings| settings.learning_history_enabled = enabled)
    }

    pub(crate) fn matching_mistake_tolerance(&self) -> u8 {
        self.read().matching_mistake_tolerance.min(2)
    }

    pub(crate) fn set_matching_mistake_tolerance(&self, tolerance: u8) -> Result<(), String> {
        if tolerance > 2 {
            return Err("Matching mistake tolerance must be between 0 and 2".to_owned());
        }
        self.update(|settings| settings.matching_mistake_tolerance = tolerance)
    }

    pub(crate) fn hanzi_animation_speed(&self) -> HanziAnimationSpeed {
        self.read().hanzi_animation_speed
    }

    pub(crate) fn set_hanzi_animation_speed(
        &self,
        speed: HanziAnimationSpeed,
    ) -> Result<(), String> {
        self.update(|settings| settings.hanzi_animation_speed = speed)
    }

    pub(crate) fn matching_autoplay_enabled(&self) -> bool {
        self.read().matching_autoplay
    }

    pub(crate) fn set_matching_autoplay(&self, enabled: bool) -> Result<(), String> {
        self.update(|settings| settings.matching_autoplay = enabled)
    }

    pub(crate) fn image_server_url(&self) -> String {
        self.read()
            .image_server_url
            .unwrap_or_else(|| DEFAULT_URL.to_owned())
    }

    pub(crate) fn set_image_server_url(&self, url: &str) -> Result<(), String> {
        let url = validate_api_url(url)
            .map_err(str::to_owned)?;
        self.update(|settings| {
            settings.image_server_url = Some(url.to_owned());
        })
    }

    pub(crate) fn reset_image_server_url(&self) -> Result<(), String> {
        self.update(|settings| settings.image_server_url = None)
    }
}

#[cfg(test)]
mod matching_assessment_preference_tests {
    use super::Preferences;

    #[test]
    fn matching_mistake_tolerance_defaults_to_strict_and_round_trips() {
        let mut preferences = Preferences::default();
        assert_eq!(preferences.matching_mistake_tolerance, 0);
        preferences.matching_mistake_tolerance = 2;
        let json = serde_json::to_string(&preferences).unwrap();
        let restored = Preferences::parse(&json).unwrap();
        assert_eq!(restored.matching_mistake_tolerance, 2);
    }
}

#[cfg(test)]
mod hanzi_animation_preference_tests {
    use super::{HanziAnimationSpeed, Preferences};

    #[test]
    fn defaults_to_existing_replay_timing() {
        let preferences = Preferences::default();
        assert_eq!(preferences.hanzi_animation_speed, HanziAnimationSpeed::Normal);
        assert_eq!(preferences.hanzi_animation_speed.stroke_interval_ms(), 850);
        assert_eq!(preferences.hanzi_animation_speed.reveal_duration_ms(), 750);
    }

    #[test]
    fn serializes_and_restores_selected_speed() {
        let mut preferences = Preferences::default();
        preferences.hanzi_animation_speed = HanziAnimationSpeed::VeryFast;
        let json = serde_json::to_string(&preferences).unwrap();
        assert_eq!(Preferences::parse(&json).unwrap(), preferences);
        assert_eq!(Preferences::parse(r#"{"preset":"jade"}"#).unwrap().hanzi_animation_speed, HanziAnimationSpeed::Normal);
        assert_eq!(HanziAnimationSpeed::from_key("fast"), Some(HanziAnimationSpeed::Fast));
        assert_eq!(HanziAnimationSpeed::from_key("garbage"), None);
    }

    #[test]
    fn all_speeds_keep_visual_and_completion_intervals_ordered() {
        for (speed, _) in HanziAnimationSpeed::ALL {
            assert!(speed.reveal_duration_ms() < speed.stroke_interval_ms());
            assert!(speed.pulse_duration_ms() > 0);
        }
    }
}
