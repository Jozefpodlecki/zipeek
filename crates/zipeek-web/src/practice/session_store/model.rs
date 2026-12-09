use super::{PracticeSessionId, SentenceSnapshot, SessionVocabulary};
use super::evidence::SessionEvidenceState;
use zipeek_exercises::character_hunt::Difficulty as HuntDifficulty;
use crate::practice::generated::GenerationFailure;
use crate::practice::grammar_selection::GrammarSelection;
use crate::practice::options::{
    AuthoredOptions, CharacterBuilderOptions, ListeningChoiceOptions, MosaicOptions,
    SentenceBuilderOptions, SentenceTransformationOptions, TypeExerciseOptions,
    VocabularyExerciseOptions, WriteHanziOptions,
};
use crate::settings::EvidenceSubmission;
use zipeek_exercises::ai_narrative::NarrativeSettings;
use zipeek_exercises::build_hanzi::BuildHanziOptions;
use zipeek_exercises::image_questions::ImageVocabularyOptions;
use zipeek_exercises::phrase_builder::PhraseOptions;
use zipeek_pedagogy::RecognitionPolicy;
use zipeek_pedagogy::learning::LearningTime;

use super::assessment::ExerciseOutcome;
use crate::practice::observations::ObservationFailure;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;
use zipeek_db::wasm::{BrowserLockError, JsInteropError};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExerciseReadiness {
    Ready,
    Unavailable(String),
    NeedsGeneration,
    Queued,
    Generating,
    Failed(GenerationFailure),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchingConfiguration {
    pub formats: Vec<String>,
    pub reverse_matching: bool,
    pub pair_count: u8,
    pub show_pinyin: bool,
    pub play_hanzi_audio: bool,
}

impl Default for MatchingConfiguration {
    fn default() -> Self {
        Self {
            formats: vec!["hanzi-eng".to_owned()],
            reverse_matching: false,
            pair_count: 4,
            show_pinyin: true,
            play_hanzi_audio: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultipleChoiceConfiguration {
    pub formats: Vec<String>,
}

impl Default for MultipleChoiceConfiguration {
    fn default() -> Self {
        Self {
            formats: vec!["hanzi-to-meaning".to_owned()],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentenceTranslationConfiguration {
    pub direction: String,
    pub show_pinyin: bool,
    #[serde(default)]
    pub show_slots: bool,
    #[serde(default)]
    pub highlight_boundary_words: bool,
    #[serde(default)]
    pub play_source_audio: bool,
}

impl Default for SentenceTranslationConfiguration {
    fn default() -> Self {
        Self {
            direction: default_translation_direction(),
            show_pinyin: true,
            show_slots: false,
            highlight_boundary_words: false,
            play_source_audio: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoryBuilderConfiguration(
    pub NarrativeSettings,
    #[serde(default)] pub GrammarSelection,
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingComprehensionConfiguration(
    pub NarrativeSettings,
    #[serde(default)] pub GrammarSelection,
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationPracticeConfiguration(
    pub NarrativeSettings,
    #[serde(default)] pub GrammarSelection,
);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeakingConfiguration(pub AuthoredOptions);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterHuntConfiguration {
    pub difficulty: HuntDifficulty,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordMosaicsConfiguration(pub MosaicOptions);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FillBlankConfiguration(pub AuthoredOptions);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioDictationConfiguration(pub AuthoredOptions);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpotMistakeConfiguration(pub AuthoredOptions);

#[cfg(debug_assertions)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestExerciseConfiguration {
    pub duration_ms: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "settings", rename_all = "snake_case")]
pub enum ExerciseConfiguration {
    CharacterBuilder(CharacterBuilderOptions),
    SentenceBuilder(SentenceBuilderOptions),
    ImageVocabulary(ImageVocabularyOptions),
    TypeExercise(TypeExerciseOptions),
    WriteHanzi(WriteHanziOptions),
    BuildHanzi(BuildHanziOptions),
    ListeningChoice(ListeningChoiceOptions),
    Matching(MatchingConfiguration),
    MultipleChoice(MultipleChoiceConfiguration),
    SentenceTranslation(SentenceTranslationConfiguration),
    PhraseBuilder(PhraseOptions),
    StoryBuilder(StoryBuilderConfiguration),
    ReadingComprehension(ReadingComprehensionConfiguration),
    ConversationPractice(ConversationPracticeConfiguration),
    DialogueResponse(ConversationPracticeConfiguration),
    SentenceTransformation(SentenceTransformationOptions),
    #[cfg(debug_assertions)]
    TestExercise(TestExerciseConfiguration),
    Speaking(SpeakingConfiguration),
    CharacterHunt(CharacterHuntConfiguration),
    WordMosaics(WordMosaicsConfiguration),
    FillBlank(FillBlankConfiguration),
    AudioDictation(AudioDictationConfiguration),
    SpotMistake(SpotMistakeConfiguration),
}

impl ExerciseConfiguration {
    pub fn narrative_settings(&self) -> Option<NarrativeSettings> {
        match self {
            Self::StoryBuilder(settings) => Some(settings.0),
            Self::ReadingComprehension(settings) => Some(settings.0),
            Self::ConversationPractice(settings) | Self::DialogueResponse(settings) => {
                Some(settings.0)
            }
            _ => None,
        }
    }

    pub fn for_exercise(exercise_id: &str) -> Self {
        match exercise_id {
            #[cfg(debug_assertions)]
            "test-exercise" => Self::TestExercise(TestExerciseConfiguration { duration_ms: 5_000 }),
            "character-builder" => Self::CharacterBuilder(CharacterBuilderOptions::default()),
            "sentence-builder" => Self::SentenceBuilder(SentenceBuilderOptions::default()),
            "type" => Self::TypeExercise(TypeExerciseOptions::default()),
            "build-hanzi" => Self::BuildHanzi(Default::default()),
            "write-hanzi" => Self::WriteHanzi(WriteHanziOptions::default()),
            "listening-choice" => Self::ListeningChoice(ListeningChoiceOptions::default()),
            "image-vocabulary" => Self::ImageVocabulary(ImageVocabularyOptions::default()),
            "matching" => Self::Matching(MatchingConfiguration::default()),
            "multiple-choice" => Self::MultipleChoice(MultipleChoiceConfiguration::default()),
            "sentence-transformation" => {
                Self::SentenceTransformation(SentenceTransformationOptions::default())
            }
            "story-builder" => Self::StoryBuilder(StoryBuilderConfiguration(
                NarrativeSettings::default(),
                Default::default(),
            )),
            "reading-comprehension" => Self::ReadingComprehension(
                ReadingComprehensionConfiguration(NarrativeSettings::default(), Default::default()),
            ),
            "dialogue-response" => Self::DialogueResponse(ConversationPracticeConfiguration(
                NarrativeSettings::default(),
                Default::default(),
            )),
            "conversation-practice" => Self::ConversationPractice(
                ConversationPracticeConfiguration(NarrativeSettings::default(), Default::default()),
            ),
            "phrase-builder" => Self::PhraseBuilder(PhraseOptions::default()),
            "sentence-translation" => {
                Self::SentenceTranslation(SentenceTranslationConfiguration::default())
            }
            "speaking" => Self::Speaking(SpeakingConfiguration::default()),
            "character-hunt" => Self::CharacterHunt(CharacterHuntConfiguration::default()),
            "word-mosaics" => Self::WordMosaics(WordMosaicsConfiguration::default()),
            "fill-blank" => Self::FillBlank(FillBlankConfiguration::default()),
            "audio-dictation" => Self::AudioDictation(AudioDictationConfiguration::default()),
            "spot-mistake" => Self::SpotMistake(SpotMistakeConfiguration::default()),
            _ => panic!("Unknown exercise ID: {exercise_id}"),
        }
    }

    pub fn vocabulary_options(&self) -> Option<VocabularyExerciseOptions> {
        match self {
            Self::CharacterBuilder(options) => {
                Some(VocabularyExerciseOptions::CharacterBuilder(*options))
            }
            Self::TypeExercise(options) => Some(VocabularyExerciseOptions::TypeExercise(*options)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PracticeStep {
    pub id: String,
    pub exercise_id: String,
    pub configuration_id: String,
    pub instance_seed: u64,
    pub readiness: ExerciseReadiness,
    pub outcome: Option<ExerciseOutcome>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub learning_time: Option<LearningTime>,
    pub generated_instance: Option<String>,
    pub generation_attempt: u32,
    #[serde(default)]
    pub quiz_format: Option<String>,
    #[serde(default)]
    pub reverse_matching: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionMode {
    #[default]
    Fixed,
    Endless,
}

impl SessionMode {
    pub fn is_endless(self) -> bool {
        matches!(self, Self::Endless)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PracticeSession {
    pub id: PracticeSessionId,
    pub revision: u64,
    pub current: usize,
    pub vocabulary: SessionVocabulary,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sentences: Option<SentenceSnapshot>,
    pub exercise_configurations: BTreeMap<String, ExerciseConfiguration>,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub session_mode: SessionMode,
    #[serde(default)]
    pub scheduling_seed: u64,
    #[serde(default)]
    pub matching_mistake_tolerance: u8,
    pub recognition_policy: RecognitionPolicy,
    pub evidence_submission: EvidenceSubmission,
    #[serde(default, skip_serializing_if = "SessionEvidenceState::is_pending")]
    pub(super) evidence: SessionEvidenceState,

    pub completed_at: Option<DateTime<Utc>>,
    pub steps: Vec<PracticeStep>,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PracticeSessionError {
    #[error("Invalid Practice session ID")]
    InvalidId,
    #[error("Invalid Practice schedule: {0}")]
    InvalidSchedule(String),
    #[error("Invalid stored Practice session")]
    InvalidStoredSession,
    #[error("Practice session not found")]
    NotFound,
    #[error("Operation targets the wrong Practice session")]
    WrongSession,
    #[error("Practice session changed; reload before retrying")]
    OutOfDate,
    #[error("Practice exercise is not ready")]
    NotReady,
    #[error("Practice session has already finished")]
    AlreadyFinished,
    #[error("An unfinished Practice session already exists")]
    ExistingSession,
    #[error("Previously recorded Practice evidence conflicts with the saved round")]
    ConflictingEvidence,
    #[error("Learning history is disabled; enable it to submit previously captured evidence")]
    RecordingDisabled,
    #[error("Invalid Practice exercise result")]
    InvalidResult,
    #[error("Stale Practice generation response")]
    StaleGeneration,
    #[error(transparent)]
    Lock(#[from] BrowserLockError),
    #[error(transparent)]
    BrowserStorage(#[from] JsInteropError),
    #[error("Practice observation recording failed: {0}")]
    Observation(#[from] ObservationFailure),
    #[error("Practice session storage failed: {0}")]
    Storage(String),
}

pub(super) fn default_translation_direction() -> String {
    "mixed".to_owned()
}

pub(super) fn valid_translation_direction(direction: &str) -> bool {
    matches!(direction, "mixed" | "zh-to-en" | "en-to-zh")
}

pub(super) fn resumable_scores_supported(exercise_id: &str) -> bool {
    matches!(
        exercise_id,
        "sentence-translation"
            | "phrase-builder"
            | "story-builder"
            | "reading-comprehension"
            | "conversation-practice"
            | "dialogue-response"
            | "fill-blank"
            | "audio-dictation"
            | "spot-mistake"
            | "sentence-transformation"
            | "listening-choice"
            | "matching"
            | "multiple-choice"
            | "sentence-builder"
            | "type"
            | "character-builder"
            | "build-hanzi"
            | "word-mosaics"
            | "write-hanzi"
    )
}
