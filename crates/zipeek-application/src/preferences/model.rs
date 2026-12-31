use super::*;
use crate::runtime::{RuntimeKind, WindowGeometry};
use crate::service_providers::AiProvider;
use crate::speech::*;
use serde::{Deserialize, Serialize};
use serde_json::Error as SerdeJsonError;
use std::collections::BTreeMap;
use zipeek_pedagogy::RecognitionPolicy;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub practice_profiles: BTreeMap<String, String>,
    pub pronunciation_voice: Option<String>,
    pub expressive_voice: Option<String>,
    pub onboarding_complete: bool,
    pub primary_geometry: Option<WindowGeometry>,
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
    pub auto_continue_exercises: bool,
    pub auto_continue_delay_seconds: u8,
    pub ai_generation_retries: u8,
    pub illustrations: IllustrationPreferences,
    pub presentation: PresentationPreferences,
    pub discovery: DiscoveryPreferences,
    pub matching_mistake_tolerance: u8,
    pub recognition_policy: RecognitionPolicy,
    pub evidence_submission: EvidenceSubmission,
    pub hanzi_animation_speed: HanziAnimationSpeed,
    pub learning_history_enabled: bool,
    pub history_retention: HistoryRetention,
    pub review_focus: ReviewFocus,
    pub hidden_drawer_items: Vec<DrawerDestination>,
    pub shown_drawer_items: Vec<DrawerDestination>,
    pub drawer_order: Vec<DrawerDestination>,
    pub hsk_defaults: HskPreferences,
    pub learning_target: Option<(u8, u8)>,
    pub image_server_url: Option<String>,
    pub ai_provider_preference: Option<AiProvider>,
    pub ai_url: String,
    pub ai_model: String,
    pub ai_external_url: String,
    pub ai_external_model: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            practice_profiles: Default::default(),
            pronunciation_voice: None,
            expressive_voice: None,
            onboarding_complete: false,
            primary_geometry: None,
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
            auto_continue_exercises: true,
            auto_continue_delay_seconds: 1,
            ai_generation_retries: DEFAULT_GENERATION_RETRIES,
            illustrations: Default::default(),
            presentation: Default::default(),
            discovery: Default::default(),
            matching_mistake_tolerance: 0,
            recognition_policy: Default::default(),
            evidence_submission: EvidenceSubmission::default(),
            hanzi_animation_speed: HanziAnimationSpeed::Normal,
            learning_history_enabled: false,
            history_retention: HistoryRetention::default(),
            review_focus: ReviewFocus::default(),
            hidden_drawer_items: Vec::new(),
            shown_drawer_items: Vec::new(),
            drawer_order: Vec::new(),
            hsk_defaults: HskPreferences::default(),
            learning_target: None,
            image_server_url: None,
            ai_provider_preference: None,
            ai_url: "http://127.0.0.1:1234/v1/".to_owned(),
            ai_model: String::new(),
            ai_external_url: String::new(),
            ai_external_model: String::new(),
        }
    }
}

impl Preferences {
    pub fn validate(&self) -> Result<(), PreferenceError> {
        self.history_retention.validate()?;
        for voice in [&self.pronunciation_voice, &self.expressive_voice]
            .into_iter()
            .flatten()
        {
            if voice.is_empty()
                || voice.len() > 64
                || !voice
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
            {
                return Err(PreferenceError::InvalidVoice);
            }
        }
        if !self.recognition_policy.valid() {
            return Err(PreferenceError::InvalidRecognitionPolicy);
        }
        if self.matching_mistake_tolerance > 2 {
            return Err(PreferenceError::InvalidMatchingMistakeTolerance);
        }
        if self.ai_generation_retries > MAX_GENERATION_RETRIES {
            return Err(PreferenceError::InvalidGenerationRetries);
        }
        if self.auto_continue_delay_seconds > 2 {
            return Err(PreferenceError::InvalidContinuationDelay);
        }
        if self.illustrations.frequency > 100 {
            return Err(PreferenceError::InvalidIllustrationFrequency);
        }
        Ok(())
    }

    pub fn drawer_visible(&self, id: &DrawerDestination, default_visible: bool) -> bool {
        !self.hidden_drawer_items.contains(id)
            && (default_visible || self.shown_drawer_items.contains(id))
    }

    pub fn set_drawer_visibility(&mut self, id: &DrawerDestination, visible: bool) {
        self.hidden_drawer_items.retain(|entry| entry != id);
        self.shown_drawer_items.retain(|entry| entry != id);
        if visible {
            self.shown_drawer_items.push(id.clone());
        } else {
            self.hidden_drawer_items.push(id.clone());
        }
    }

    pub fn swap_drawer_destinations(
        &mut self,
        available_order: &[DrawerDestination],
        first: &DrawerDestination,
        second: &DrawerDestination,
    ) {
        if !available_order.contains(first) || !available_order.contains(second) {
            return;
        }
        let mut order = Vec::new();
        for id in self.drawer_order.iter().chain(available_order) {
            if !order.contains(id) {
                order.push(id.clone());
            }
        }
        if let (Some(a), Some(b)) = (
            order.iter().position(|id| id == first),
            order.iter().position(|id| id == second),
        ) {
            order.swap(a, b);
            self.drawer_order = order;
        }
    }

    pub fn matching_mistake_tolerance(&self) -> u8 {
        self.matching_mistake_tolerance.min(2)
    }

    pub fn effective_ai_provider(&self, runtime: RuntimeKind) -> Option<AiProvider> {
        let provider = self
            .ai_provider_preference
            .clone()
            .unwrap_or_else(|| AiProvider::default_for(runtime));
        provider.permitted_on(runtime).then_some(provider)
    }

    pub fn generation_retries(&self) -> u8 {
        self.ai_generation_retries.min(MAX_GENERATION_RETRIES)
    }

    pub fn parse(json: &str) -> Result<Self, SerdeJsonError> {
        serde_json::from_str(json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service_providers::RemoteHost;

    #[test]
    fn effective_preferences_preserve_runtime_and_matching_bounds() {
        let mut preferences = Preferences::default();
        assert_eq!(
            preferences.effective_ai_provider(RuntimeKind::Desktop),
            Some(AiProvider::ManagedLocal)
        );
        assert_eq!(
            preferences.effective_ai_provider(RuntimeKind::Browser),
            Some(AiProvider::Disabled)
        );
        preferences.ai_provider_preference = Some(AiProvider::ManagedLocal);
        assert_eq!(
            preferences.effective_ai_provider(RuntimeKind::Browser),
            None
        );
        preferences.matching_mistake_tolerance = 9;
        assert_eq!(preferences.matching_mistake_tolerance(), 2);
    }

    #[test]
    fn drawer_preferences_round_trip_current_and_unknown_ids() {
        let preferences = Preferences::parse(r#"{"drawer_order":["hanzi.studio","core.home","future.feature"],"hidden_drawer_items":["hanzi.studio","core.record"],"shown_drawer_items":["future.feature"]}"#).unwrap();
        assert_eq!(
            preferences
                .drawer_order
                .iter()
                .map(DrawerDestination::as_str)
                .collect::<Vec<_>>(),
            vec!["hanzi.studio", "core.home", "future.feature"]
        );
        assert_eq!(
            preferences
                .hidden_drawer_items
                .iter()
                .map(DrawerDestination::as_str)
                .collect::<Vec<_>>(),
            vec!["hanzi.studio", "core.record"]
        );
        let encoded = serde_json::to_string(&preferences).unwrap();
        assert_eq!(Preferences::parse(&encoded).unwrap(), preferences);
    }

    #[test]
    fn obsolete_drawer_values_are_not_mapped_to_current_destinations() {
        let preferences = Preferences::parse(
            r#"{"drawer_order":["WriteHanzi","Home"],"hidden_drawer_items":["/hanzi-studio","/record"]}"#,
        )
        .unwrap();
        let studio = DrawerDestination::new("hanzi.studio");
        let record = DrawerDestination::new("core.record");
        assert!(!preferences.drawer_order.contains(&studio));
        assert!(preferences.drawer_visible(&studio, true));
        assert!(preferences.drawer_visible(&record, true));
        assert_eq!(preferences.drawer_order[0].as_str(), "WriteHanzi");
    }

    #[test]
    fn explicit_visibility_overrides_default_and_absent_destinations_keep_order() {
        let mut preferences = Preferences::default();
        let home = DrawerDestination::new("core.home");
        let hanzi = DrawerDestination::new("hanzi.studio");
        let absent = DrawerDestination::new("future.feature");
        assert!(!preferences.drawer_visible(&hanzi, false));
        preferences.set_drawer_visibility(&hanzi, true);
        assert!(preferences.drawer_visible(&hanzi, false));
        preferences.set_drawer_visibility(&hanzi, false);
        assert!(!preferences.drawer_visible(&hanzi, true));
        preferences.drawer_order = vec![home.clone(), absent.clone(), hanzi.clone()];
        preferences.swap_drawer_destinations(&[home.clone(), hanzi.clone()], &home, &hanzi);
        assert_eq!(preferences.drawer_order, vec![hanzi, absent, home]);
    }

    #[test]
    fn provider_preference_round_trips_without_altering_legacy_endpoints() {
        let mut preferences = Preferences::parse(
            r#"{"ai_model":"existing-model","ai_url":"http://127.0.0.1:1234/v1/"}"#,
        )
        .unwrap();
        assert_eq!(preferences.ai_provider_preference, None);
        let existing_url = preferences.ai_url.clone();
        preferences.ai_provider_preference = Some(AiProvider::Remote {
            host: RemoteHost::parse("192.168.1.123", "8443").unwrap(),
        });
        let encoded = serde_json::to_string(&preferences).unwrap();
        let restored = Preferences::parse(&encoded).unwrap();
        assert_eq!(restored, preferences);
        assert_eq!(restored.ai_url, existing_url);
        assert_eq!(restored.ai_model, "existing-model");
        assert!(Preferences::parse(r#"{"ai_provider_preference":{"kind":"remote","host":{"address":"8.8.8.8","port":8443}}}"#).is_err());
    }
}
