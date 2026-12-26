use crate::appearance::*;
use zipeek_application::preferences::*;
use zipeek_application::runtime::RuntimeKind;
use zipeek_application::service_providers::AiProvider;
use zipeek_local_tls::is_previous_managed_image_url;
use zipeek_pedagogy::RecognitionPolicy;
use zipeek_plugin_web::practice::typography::ExerciseTypography;
use zipeek_services::image_generation::*;
use zipeek_services::preferences::*;

#[derive(Clone, Debug, PartialEq)]
pub struct PreferencesService(PreferencesStore);

impl PreferencesService {
    pub fn ensure_current(&self) -> Result<(), String> {
        self.0.ensure_current().map_err(|error| error.to_string())
    }

    pub fn new(store: PreferencesStore) -> Self {
        Self(store)
    }

    pub fn store(&self) -> &PreferencesStore {
        &self.0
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

    pub async fn ensure_initialized(&self) -> Result<(), String> {
        self.0
            .ensure_initialized()
            .await
            .map_err(|error| error.to_string())
    }

    pub async fn update(&self, change: impl FnOnce(&mut Preferences)) -> Result<(), String> {
        self.0
            .update(change)
            .await
            .map_err(|error| error.to_string())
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
        self.0
            .recording_enabled()
            .map_err(|error| error.to_string())
    }

    pub async fn set_evidence_submission(&self, value: EvidenceSubmission) -> Result<(), String> {
        self.update(|settings| settings.evidence_submission = value)
            .await
    }

    pub async fn set_recognition_policy(&self, policy: RecognitionPolicy) -> Result<(), String> {
        if !policy.valid() {
            return Err("Invalid recognition policy".to_owned());
        }
        self.update(|settings| settings.recognition_policy = policy)
            .await
    }

    pub fn matching_mistake_tolerance(&self) -> u8 {
        self.read().matching_mistake_tolerance()
    }

    pub async fn set_matching_mistake_tolerance(&self, tolerance: u8) -> Result<(), String> {
        if tolerance > 2 {
            return Err("Matching mistake tolerance must be between 0 and 2".to_owned());
        }
        self.update(|settings| settings.matching_mistake_tolerance = tolerance)
            .await
    }

    pub fn hanzi_animation_speed(&self) -> HanziAnimationSpeed {
        self.read().hanzi_animation_speed
    }

    pub async fn set_hanzi_animation_speed(
        &self,
        speed: HanziAnimationSpeed,
    ) -> Result<(), String> {
        self.update(|settings| settings.hanzi_animation_speed = speed)
            .await
    }

    pub fn ai_provider_preference(
        &self,
        runtime: RuntimeKind,
    ) -> Result<AiProvider, PreferencesError> {
        self.0
            .read_checked()?
            .effective_ai_provider(runtime)
            .ok_or(PreferencesError::UnsupportedAiProvider)
    }

    pub async fn set_ai_provider_preference(
        &self,
        runtime: RuntimeKind,
        provider: AiProvider,
    ) -> Result<(), PreferencesError> {
        if !provider.permitted_on(runtime) {
            return Err(PreferencesError::UnsupportedAiProvider);
        }
        self.0
            .update(|settings| settings.ai_provider_preference = Some(provider))
            .await
    }

    pub fn image_server_url(&self) -> String {
        self.read()
            .image_server_url
            .filter(|url| !is_previous_managed_image_url(url))
            .unwrap_or_else(|| DEFAULT_URL.to_owned())
    }

    pub async fn set_image_server_url(&self, url: &str) -> Result<(), String> {
        let url = validate_api_url(url).map_err(str::to_owned)?;
        self.update(|settings| {
            settings.image_server_url = Some(url.to_owned());
        })
        .await
    }

    pub async fn reset_image_server_url(&self) -> Result<(), String> {
        self.update(|settings| settings.image_server_url = None)
            .await
    }
}
