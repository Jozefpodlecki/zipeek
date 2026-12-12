use super::DiscoveryPreferences;
use super::DrawerDestination;
use super::IllustrationPreferences;
use super::{DEFAULT_GENERATION_RETRIES, MAX_GENERATION_RETRIES};
use super::{
    EvidenceSubmission, ExerciseHanziSize, ExerciseHanziSpacing, HanziAnimationSpeed,
    HskPreferences, ReviewFocus,
};
use crate::speech::{SttProvider, TtsProvider};
use serde::{Deserialize, Serialize};
use serde_json::Error as SerdeJsonError;
use zipeek_pedagogy::RecognitionPolicy;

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
    pub ai_generation_retries: u8,
    pub illustrations: IllustrationPreferences,
    pub discovery: DiscoveryPreferences,
    pub matching_mistake_tolerance: u8,
    pub recognition_policy: RecognitionPolicy,
    pub evidence_submission: EvidenceSubmission,
    pub hanzi_animation_speed: HanziAnimationSpeed,
    pub learning_history_enabled: bool,
    pub review_focus: ReviewFocus,
    pub hidden_drawer_items: Vec<String>,
    pub drawer_order: Vec<DrawerDestination>,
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
            ai_generation_retries: DEFAULT_GENERATION_RETRIES,
            illustrations: Default::default(),
            discovery: Default::default(),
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
    pub fn generation_retries(&self) -> u8 {
        self.ai_generation_retries.min(MAX_GENERATION_RETRIES)
    }

    pub fn parse(json: &str) -> Result<Self, SerdeJsonError> {
        serde_json::from_str(json)
    }
}
