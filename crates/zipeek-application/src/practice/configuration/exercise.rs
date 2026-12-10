use zipeek_exercises::character_builder::CharacterBuilderOptions;
use zipeek_exercises::word_mosaics::MosaicOptions;
use zipeek_exercises::vocabulary_round::VocabularyExerciseOptions;
use super::{
    AuthoredOptions, GrammarSelection, ListeningChoiceOptions,
    SentenceBuilderOptions, SentenceTransformationOptions,
    WriteHanziOptions,
};
use zipeek_exercises::typed_vocabulary::TypeExerciseOptions;
use serde::{Deserialize, Serialize};
use zipeek_exercises::ai_narrative::NarrativeSettings;
use zipeek_exercises::build_hanzi::BuildHanziOptions;
use zipeek_exercises::character_hunt::Difficulty as HuntDifficulty;
use zipeek_exercises::image_questions::ImageVocabularyOptions;
use zipeek_exercises::phrase_builder::PhraseOptions;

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

fn default_translation_direction() -> String {
    "mixed".to_owned()
}

pub fn valid_translation_direction(direction: &str) -> bool {
    matches!(direction, "mixed" | "zh-to-en" | "en-to-zh")
}

pub fn resumable_scores_supported(exercise_id: &str) -> bool {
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
