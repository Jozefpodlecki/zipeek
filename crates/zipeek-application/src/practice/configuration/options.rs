use zipeek_exercises::ai_narrative::NarrativeSettings;
use zipeek_exercises::authored::AuthoredOptions;
use zipeek_exercises::build_hanzi::BuildHanziOptions;
use zipeek_exercises::character_builder::CharacterBuilderOptions;
use zipeek_exercises::image_questions::ImageVocabularyOptions;
use zipeek_exercises::local_quiz::SelectionCounts;
use zipeek_exercises::phrase_builder::PhraseOptions;
use zipeek_exercises::typed_vocabulary::TypeExerciseOptions;
use zipeek_exercises::vocabulary_round::VocabularyExerciseOptions;
use zipeek_exercises::word_mosaics::MosaicOptions;
use zipeek_exercises::{
    listening_choice::ListeningChoiceOptions, sentence_builder::SentenceBuilderOptions,
};
use zipeek_pedagogy::writing::*;

use serde::{Deserialize, Serialize};
use zipeek_exercises::sentence_transformation::AnswerMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentenceTransformationOptions {
    pub answer_mode: AnswerMode,
    #[serde(default)]
    pub show_pinyin: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WritingGuidance {
    None,
    #[default]
    StartCue,
    FullGuide,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StrokeAssistance {
    #[default]
    AfterThree,
    AfterFive,
    Off,
}

impl StrokeAssistance {
    pub fn threshold(self) -> Option<usize> {
        match self {
            Self::AfterThree => Some(3),
            Self::AfterFive => Some(5),
            Self::Off => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WriteHanziOptions {
    #[serde(default)]
    pub character_policy: WritingCharacterPolicy,
    #[serde(default)]
    pub mode: WritingMode,
    #[serde(default)]
    pub prefill: PrefillAmount,
    pub guidance: WritingGuidance,
    pub animation: bool,
    pub show_pinyin: bool,
    pub show_meaning: bool,
    pub playable_audio: bool,
    pub assistance: StrokeAssistance,
}

impl Default for WriteHanziOptions {
    fn default() -> Self {
        Self {
            character_policy: Default::default(),
            mode: Default::default(),
            prefill: Default::default(),
            guidance: WritingGuidance::StartCue,
            animation: true,
            show_pinyin: true,
            show_meaning: true,
            playable_audio: true,
            assistance: StrokeAssistance::AfterThree,
        }
    }
}

pub fn default_matching_pinyin() -> bool {
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PracticeExerciseOptions {
    #[serde(default)]
    pub build_hanzi: BuildHanziOptions,
    #[serde(default)]
    pub mosaic: MosaicOptions,
    #[serde(default)]
    pub authored: AuthoredOptions,
    pub matching_pairs: u8,
    #[serde(default)]
    pub selection_counts: SelectionCounts,
    #[serde(default)]
    pub selection_show_pinyin: bool,
    #[serde(default)]
    pub selection_play_hanzi_audio: bool,
    #[serde(default)]
    pub selection_autoplay_audio: bool,
    #[serde(default = "default_matching_pinyin")]
    pub translation_show_pinyin: bool,
    #[serde(default)]
    pub translation_show_slots: bool,
    #[serde(default)]
    pub translation_highlight_boundary_words: bool,
    #[serde(default)]
    pub translation_play_source_audio: bool,
    #[serde(default)]
    pub image_vocabulary: ImageVocabularyOptions,
    #[serde(default)]
    pub narrative: NarrativeSettings,
    #[serde(default = "default_matching_pinyin")]
    pub matching_show_pinyin: bool,
    #[serde(default)]
    pub matching_play_hanzi_audio: bool,
    pub sentence_transformation: SentenceTransformationOptions,
    pub character_builder: CharacterBuilderOptions,
    #[serde(default)]
    pub sentence_builder: SentenceBuilderOptions,
    #[serde(default)]
    pub phrase_builder: PhraseOptions,
    pub type_exercise: TypeExerciseOptions,
    pub write_hanzi: WriteHanziOptions,
    pub listening_choice: ListeningChoiceOptions,
}

impl Default for PracticeExerciseOptions {
    fn default() -> Self {
        Self {
            build_hanzi: Default::default(),
            mosaic: Default::default(),
            authored: Default::default(),
            matching_pairs: 4,
            selection_counts: Default::default(),
            selection_show_pinyin: true,
            selection_play_hanzi_audio: true,
            selection_autoplay_audio: false,
            translation_show_pinyin: true,
            translation_show_slots: false,
            translation_highlight_boundary_words: false,
            translation_play_source_audio: false,
            image_vocabulary: ImageVocabularyOptions::default(),
            narrative: NarrativeSettings::default(),
            matching_show_pinyin: true,
            matching_play_hanzi_audio: false,
            sentence_transformation: SentenceTransformationOptions::default(),
            character_builder: CharacterBuilderOptions::default(),
            sentence_builder: SentenceBuilderOptions::default(),
            phrase_builder: PhraseOptions::default(),
            type_exercise: TypeExerciseOptions::default(),
            write_hanzi: WriteHanziOptions::default(),
            listening_choice: ListeningChoiceOptions::default(),
        }
    }
}

impl PracticeExerciseOptions {
    pub fn for_exercise(self, exercise_id: &str) -> Option<VocabularyExerciseOptions> {
        match exercise_id {
            "character-builder" => Some(VocabularyExerciseOptions::CharacterBuilder(
                self.character_builder,
            )),
            "type" => Some(VocabularyExerciseOptions::TypeExercise(self.type_exercise)),
            "word-mosaics" => Some(VocabularyExerciseOptions::WordMosaics(self.mosaic)),
            _ => None,
        }
    }
}
