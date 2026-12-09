use super::GrammarSelection;
use zipeek_exercises::ai_narrative::NarrativeSettings;
use zipeek_exercises::build_hanzi::BuildHanziOptions;
use zipeek_exercises::image_questions::ImageVocabularyOptions;
use zipeek_exercises::phrase_builder::PhraseOptions;
use zipeek_pedagogy::writing::{PrefillAmount, WritingCharacterPolicy, WritingMode};

use serde::{Deserialize, Serialize};
use zipeek_exercises::sentence_transformation::AnswerMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnswerPolicy {
    #[default]
    Advance,
    RetryUntilCorrect,
}

impl AnswerPolicy {
    pub const fn from_retry(retry: bool) -> Self {
        if retry {
            Self::RetryUntilCorrect
        } else {
            Self::Advance
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioPreference {
    #[default]
    Hidden,
    Manual,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterBuilderOptions {
    pub answer_policy: AnswerPolicy,
    pub audio: AudioPreference,
    #[serde(default)]
    pub automatic_check: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentenceBuilderOptions {
    pub automatic_check: bool,
    pub retry_incorrect: bool,
    #[serde(default)]
    pub show_slots: bool,
}

impl Default for SentenceBuilderOptions {
    fn default() -> Self {
        Self {
            automatic_check: false,
            retry_incorrect: true,
            show_slots: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypedAnswerKind {
    #[default]
    Pinyin,
    Hanzi,
    EnglishGloss,
    ChineseMeaning,
}

impl TypedAnswerKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pinyin => "Pinyin reading",
            Self::Hanzi => "Hanzi characters",
            Self::EnglishGloss => "English gloss",
            Self::ChineseMeaning => "Chinese meaning",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Pinyin => "pinyin",
            Self::Hanzi => "hanzi",
            Self::EnglishGloss => "english-gloss",
            Self::ChineseMeaning => "chinese-meaning",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypePromptKind {
    #[default]
    Hanzi,
    Pinyin,
    EnglishMeaning,
}

impl TypePromptKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Hanzi => "Hanzi",
            Self::Pinyin => "Pinyin",
            Self::EnglishMeaning => "English meaning",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Hanzi => "hanzi",
            Self::Pinyin => "pinyin",
            Self::EnglishMeaning => "english-meaning",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypeExerciseOptions {
    pub answer_policy: AnswerPolicy,
    pub show_hint: bool,
    pub prompt_kind: TypePromptKind,
    pub answer_kind: TypedAnswerKind,
}

impl Default for TypeExerciseOptions {
    fn default() -> Self {
        Self {
            answer_policy: AnswerPolicy::Advance,
            show_hint: false,
            prompt_kind: TypePromptKind::Hanzi,
            answer_kind: TypedAnswerKind::Pinyin,
        }
    }
}

impl TypeExerciseOptions {
    pub fn with_prompt_kind(self, prompt_kind: TypePromptKind) -> Self {
        let candidate = Self { prompt_kind, ..self };
        if candidate.valid() {
            candidate
        } else {
            self
        }
    }

    pub fn valid(self) -> bool {
        match (self.prompt_kind, self.answer_kind) {
            (TypePromptKind::Hanzi, TypedAnswerKind::Pinyin | TypedAnswerKind::EnglishGloss)
            | (
                TypePromptKind::Pinyin,
                TypedAnswerKind::Hanzi
                | TypedAnswerKind::EnglishGloss
                | TypedAnswerKind::ChineseMeaning,
            )
            | (
                TypePromptKind::EnglishMeaning,
                TypedAnswerKind::Pinyin | TypedAnswerKind::Hanzi | TypedAnswerKind::ChineseMeaning,
            ) => true,
            _ => false,
        }
    }

    pub fn with_answer_kind(mut self, answer_kind: TypedAnswerKind) -> Self {
        self.answer_kind = answer_kind;
        if !self.valid() {
            self.prompt_kind = match answer_kind {
                TypedAnswerKind::Pinyin | TypedAnswerKind::EnglishGloss => TypePromptKind::Hanzi,
                TypedAnswerKind::Hanzi | TypedAnswerKind::ChineseMeaning => {
                    TypePromptKind::EnglishMeaning
                }
            };
        }
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SentenceTransformationOptions {
    pub patterns: GrammarSelection,
    pub answer_mode: AnswerMode,
    pub show_pinyin: bool,
}

impl<'de> Deserialize<'de> for SentenceTransformationOptions {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            patterns: Option<GrammarSelection>,
            pattern_index: Option<u8>,
            answer_mode: AnswerMode,
            #[serde(default)]
            show_pinyin: bool,
        }
        let wire = Wire::deserialize(deserializer)?;
        let patterns = match (wire.patterns, wire.pattern_index) {
            (Some(patterns), None) if patterns.valid() => patterns,
            (None, Some(0)) => GrammarSelection::default(),
            (None, Some(1)) => GrammarSelection::default().toggle(130),
            (None, Some(2)) => GrammarSelection::default().toggle(104),
            (None, Some(3)) => GrammarSelection::default().toggle(28),
            _ => return Err(serde::de::Error::custom("Invalid grammar selection")),
        };
        Ok(Self {
            patterns,
            answer_mode: wire.answer_mode,
            show_pinyin: wire.show_pinyin,
        })
    }
}

impl SentenceTransformationOptions {
    pub fn valid(self) -> bool {
        self.patterns.valid()
    }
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListeningHintVisibility {
    Never,
    #[default]
    AfterAnswer,
    Always,
}

impl ListeningHintVisibility {
    pub fn visible(self, answered: bool) -> bool {
        matches!(self, Self::Always) || (answered && matches!(self, Self::AfterAnswer))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListeningChoiceOptions {
    pub pinyin: ListeningHintVisibility,
    pub meaning: ListeningHintVisibility,
    pub autoplay: bool,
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
    #[serde(default)]
    pub narrative_patterns: GrammarSelection,
    pub matching_pairs: u8,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VocabularyExerciseOptions {
    CharacterBuilder(CharacterBuilderOptions),
    TypeExercise(TypeExerciseOptions),
    WordMosaics(MosaicOptions),
}

impl Default for PracticeExerciseOptions {
    fn default() -> Self {
        Self {
            build_hanzi: Default::default(),
            mosaic: Default::default(),
            authored: Default::default(),
            narrative_patterns: Default::default(),
            matching_pairs: 4,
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

impl VocabularyExerciseOptions {
    pub fn retry_incorrect(self) -> bool {
        match self {
            Self::CharacterBuilder(options) => {
                options.answer_policy == AnswerPolicy::RetryUntilCorrect
            }
            Self::TypeExercise(options) => options.answer_policy == AnswerPolicy::RetryUntilCorrect,
            Self::WordMosaics(_) => false,
        }
    }

    pub fn show_hint(self) -> bool {
        matches!(
            self,
            Self::TypeExercise(TypeExerciseOptions {
                show_hint: true,
                ..
            })
        )
    }

    pub fn automatic_check(self) -> bool {
        matches!(
            self,
            Self::CharacterBuilder(CharacterBuilderOptions {
                automatic_check: true,
                ..
            })
        )
    }

    pub fn show_audio(self) -> bool {
        matches!(
            self,
            Self::CharacterBuilder(CharacterBuilderOptions {
                audio: AudioPreference::Manual,
                ..
            })
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MosaicOptions {
    pub pairs: u8,
    pub length: u8,
    pub pinyin: bool,
}
impl Default for MosaicOptions {
    fn default() -> Self {
        Self {
            pairs: 8,
            length: 0,
            pinyin: false,
        }
    }
}
impl MosaicOptions {
    pub fn valid(self) -> bool {
        (2..=8).contains(&self.pairs) && self.length <= 4
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthoredOptions {
    pub cloze_meaning: bool,
    pub cloze_grammar: u8,
    pub cloze_mode: u8,
    pub mistake_meaning: bool,
    pub mistake_mode: u8,
    pub dictation_replays: u8,
    pub dictation_strict: bool,
    pub speaking_pinyin: bool,
    pub speaking_meaning: bool,
}
impl Default for AuthoredOptions {
    fn default() -> Self {
        Self {
            cloze_meaning: true,
            cloze_grammar: 0,
            cloze_mode: 0,
            mistake_meaning: true,
            mistake_mode: 0,
            dictation_replays: 0,
            dictation_strict: false,
            speaking_pinyin: true,
            speaking_meaning: true,
        }
    }
}
impl AuthoredOptions {
    pub fn valid(self) -> bool {
        self.mistake_mode <= 2
            && self.cloze_mode <= 2
            && self.cloze_grammar <= 2
            && self.dictation_replays <= 3
    }
}
