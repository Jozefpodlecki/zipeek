use zipeek_local_tls::is_previous_managed_image_url;
use super::{ExerciseTypography, PreferencesError, PreferencesStore};
use crate::appearance::{AppearanceSettings, CharacterSize, Density, HanziFont, Preset};
use zipeek_application::preferences::{EvidenceSubmission, HanziAnimationSpeed, Preferences};
use zipeek_application::runtime::RuntimeKind;
use zipeek_application::service_providers::AiProvider;
use zipeek_pedagogy::RecognitionPolicy;
use zipeek_services::image_generation::{DEFAULT_URL, validate_api_url};

#[derive(Clone, Debug, PartialEq)]
pub struct PreferencesService(PreferencesStore);

impl PreferencesService {
    pub fn ensure_current(&self) -> Result<(), String> {
        self.0.ensure_current().map_err(|error| error.to_string())
    }

    pub fn new(store: PreferencesStore) -> Self {
        Self(store)
    }

    pub fn read(&self) -> Preferences {
        self.0.read()
    }

    pub fn exercise_typography(&self) -> ExerciseTypography {
        ExerciseTypography::from(&self.read())
    }

    pub fn read_checked(&self) -> Result<Preferences, String> {
        self.0.read_checked().map_err(|error| error.to_string())
    }

    pub fn ensure_initialized(&self) -> Result<(), String> {
        self.0
            .ensure_initialized()
            .map_err(|error| error.to_string())
    }

    pub fn update(&self, change: impl FnOnce(&mut Preferences)) -> Result<(), String> {
        self.0.update(change).map_err(|error| error.to_string())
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

    pub fn set_recognition_policy(&self, policy: RecognitionPolicy) -> Result<(), String> {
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

    pub fn ai_provider_preference(
        &self,
        runtime: RuntimeKind,
    ) -> Result<AiProvider, PreferencesError> {
        let provider = self
            .0
            .read_checked()?
            .ai_provider_preference
            .unwrap_or_else(|| AiProvider::default_for(runtime));
        if !provider.permitted_on(runtime) {
            return Err(PreferencesError::UnsupportedAiProvider);
        }
        Ok(provider)
    }

    pub fn set_ai_provider_preference(
        &self,
        runtime: RuntimeKind,
        provider: AiProvider,
    ) -> Result<(), PreferencesError> {
        if !provider.permitted_on(runtime) {
            return Err(PreferencesError::UnsupportedAiProvider);
        }
        self.0
            .update(|settings| settings.ai_provider_preference = Some(provider))
    }

    pub fn image_server_url(&self) -> String {
        self.read()
            .image_server_url
            .filter(|url| !is_previous_managed_image_url(url))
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
