use crate::material::MaterialCapability;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalService {
    AiText,
    ImageGeneration,
}

pub fn required_external_services(exercise_id: &str) -> &'static [ExternalService] {
    definition(exercise_id).map_or(&[], |entry| entry.external_services)
}

pub fn configuration_tab(id: &str) -> &str {
    definition(id).map_or(id, |entry| entry.presentation.tab)
}

pub fn exercise_title(id: &str) -> &str {
    definition(id).map_or(id, |entry| entry.presentation.title)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerdictAuthority {
    Deterministic,
    TranslationEvaluator,
    PracticeOnly,
}

impl VerdictAuthority {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Deterministic => "deterministic",
            Self::TranslationEvaluator => "translation_evaluator",
            Self::PracticeOnly => "practice_only",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExerciseCategory {
    Vocabulary,
    Characters,
    Sentences,
    Reading,
    Listening,
}

impl ExerciseCategory {
    pub fn slug(self) -> &'static str {
        match self {
            Self::Vocabulary => "vocabulary",
            Self::Characters => "characters",
            Self::Sentences => "sentences",
            Self::Reading => "reading",
            Self::Listening => "listening",
        }
    }
}

impl ExerciseCategory {
    pub fn title(self) -> &'static str {
        match self {
            Self::Vocabulary => "Vocabulary",
            Self::Characters => "Characters",
            Self::Sentences => "Sentences & grammar",
            Self::Reading => "Reading",
            Self::Listening => "Listening & speaking",
        }
    }
    pub const ALL: [Self; 5] = [
        Self::Vocabulary,
        Self::Characters,
        Self::Sentences,
        Self::Reading,
        Self::Listening,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExerciseIcon {
    BookOpen,
    FileText,
    GraduationCap,
    Grid,
    Headphones,
    Image,
    Keyboard,
    Languages,
    Layers,
    LayoutGrid,
    MessageCircle,
    Mic,
    Pencil,
    Puzzle,
    Search,
    Shuffle,
    Volume2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExercisePresentation {
    pub title: &'static str,
    pub description: &'static str,
    pub icon: ExerciseIcon,
    pub tab: &'static str,
    pub category: ExerciseCategory,
    pub quick: bool,
    pub configuration_order: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExerciseId {
    Matching,
    MultipleChoice,
    SentenceTranslation,
    PhraseBuilder,
    ListeningChoice,
    Speaking,
    ImageVocabulary,
    CharacterHunt,
    TypeExercise,
    CharacterBuilder,
    WordMosaics,
    FillBlank,
    AudioDictation,
    SentenceBuilder,
    SentenceTransformation,
    SpotMistake,
    BuildHanzi,
    WriteHanzi,
    StoryBuilder,
    ReadingComprehension,
    ConversationPractice,
    DialogueResponse,
    TestExercise,
}

impl ExerciseId {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Matching => "matching",
            Self::MultipleChoice => "multiple-choice",
            Self::SentenceTranslation => "sentence-translation",
            Self::PhraseBuilder => "phrase-builder",
            Self::ListeningChoice => "listening-choice",
            Self::Speaking => "speaking",
            Self::ImageVocabulary => "image-vocabulary",
            Self::CharacterHunt => "character-hunt",
            Self::TypeExercise => "type",
            Self::CharacterBuilder => "character-builder",
            Self::WordMosaics => "word-mosaics",
            Self::FillBlank => "fill-blank",
            Self::AudioDictation => "audio-dictation",
            Self::SentenceBuilder => "sentence-builder",
            Self::SentenceTransformation => "sentence-transformation",
            Self::SpotMistake => "spot-mistake",
            Self::BuildHanzi => "build-hanzi",
            Self::WriteHanzi => "write-hanzi",
            Self::StoryBuilder => "story-builder",
            Self::ReadingComprehension => "reading-comprehension",
            Self::ConversationPractice => "conversation-practice",
            Self::DialogueResponse => "dialogue-response",
            Self::TestExercise => "test-exercise",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionHost {
    Fixed,
    FixedAndEndless,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExerciseInteraction {
    MatchingPairs,
    SingleSelection,
    MultipleSelection,
    SequenceBuilder,
    TextInput,
    GridSearch,
    SpeechRecording,
    SpatialAssembly,
    StrokeTracing,
    GapSelection,
    SpanSelection,
}

impl ExerciseInteraction {
    pub const fn code(self) -> &'static str {
        match self {
            Self::MatchingPairs => "matching_pairs",
            Self::SingleSelection => "single_selection",
            Self::MultipleSelection => "multiple_selection",
            Self::SequenceBuilder => "sequence_builder",
            Self::TextInput => "text_input",
            Self::GridSearch => "grid_search",
            Self::SpeechRecording => "speech_recording",
            Self::SpatialAssembly => "spatial_assembly",
            Self::StrokeTracing => "stroke_tracing",
            Self::GapSelection => "gap_selection",
            Self::SpanSelection => "span_selection",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExerciseDefinition {
    pub identity: ExerciseId,
    pub session_host: SessionHost,
    pub version: u32,
    pub presentation: ExercisePresentation,
    pub material: MaterialCapability,
    pub external_services: &'static [ExternalService],
    pub interactions: &'static [ExerciseInteraction],
    pub description: &'static str,
    pub visible_input_contract: &'static str,
    pub learner_output_contract: &'static str,
    pub verdict_authority: VerdictAuthority,
}

impl ExerciseDefinition {
    pub const fn id(&self) -> &'static str {
        self.identity.as_str()
    }

    pub fn accepts_catalogue_contract(
        &self,
        exercise_code: &str,
        implementation_code: &str,
        version: u32,
        plugin_owned: bool,
    ) -> bool {
        let core_renderer = !matches!(
            self.identity,
            ExerciseId::WriteHanzi | ExerciseId::BuildHanzi
        );
        self.id() == exercise_code
            && self.id() == implementation_code
            && self.version == version
            && core_renderer != plugin_owned
    }

    pub fn accepts_scored_results(&self) -> bool {
        self.verdict_authority != VerdictAuthority::PracticeOnly
    }

    pub fn learner_instructions(&self) -> String {
        format!(
            "Exercise: {} (v{})\nDescription: {}\nVisible input: {}\nExpected answer: {}\nReturn only the expected answer; do not grade your own response.",
            self.id(),
            self.version,
            self.description,
            self.visible_input_contract,
            self.learner_output_contract,
        )
    }
}

mod catalogue;
pub use catalogue::*;

#[cfg(test)]
mod catalogue_projection_tests;

pub const DEFINITIONS: &[ExerciseDefinition] = &[
    TYPE_EXERCISE,
    CHARACTER_BUILDER,
    WORD_MOSAICS,
    MATCHING,
    MULTIPLE_CHOICE,
    SENTENCE_TRANSLATION,
    PHRASE_BUILDER,
    STORY_BUILDER,
    READING_COMPREHENSION,
    CONVERSATION_PRACTICE,
    DIALOGUE_RESPONSE,
    LISTENING_CHOICE,
    IMAGE_VOCABULARY,
    SPEAKING,
    CHARACTER_HUNT,
    FILL_BLANK,
    AUDIO_DICTATION,
    SENTENCE_BUILDER,
    SENTENCE_TRANSFORMATION,
    SPOT_MISTAKE,
    WRITE_HANZI,
    BUILD_HANZI,
    #[cfg(debug_assertions)]
    TEST_EXERCISE,
];

pub const PRACTICE_PLAYLIST_ORDER: [&str; 22 + cfg!(debug_assertions) as usize] = [
    MATCHING.id(),
    MULTIPLE_CHOICE.id(),
    TYPE_EXERCISE.id(),
    CHARACTER_BUILDER.id(),
    WORD_MOSAICS.id(),
    CHARACTER_HUNT.id(),
    LISTENING_CHOICE.id(),
    SENTENCE_TRANSLATION.id(),
    PHRASE_BUILDER.id(),
    STORY_BUILDER.id(),
    READING_COMPREHENSION.id(),
    CONVERSATION_PRACTICE.id(),
    DIALOGUE_RESPONSE.id(),
    SPEAKING.id(),
    IMAGE_VOCABULARY.id(),
    FILL_BLANK.id(),
    AUDIO_DICTATION.id(),
    SENTENCE_BUILDER.id(),
    SENTENCE_TRANSFORMATION.id(),
    SPOT_MISTAKE.id(),
    WRITE_HANZI.id(),
    BUILD_HANZI.id(),
    #[cfg(debug_assertions)]
    TEST_EXERCISE.id(),
];

pub fn needs_generated_content(id: &str) -> bool {
    required_external_services(id).contains(&ExternalService::AiText)
}

pub fn supports_endless_session_host(id: &str) -> bool {
    definition(id).is_some_and(|entry| entry.session_host == SessionHost::FixedAndEndless)
}

pub fn supports_resumable_session_host(id: &str) -> bool {
    definition(id).is_some()
}

pub fn definition(id: &str) -> Option<&'static ExerciseDefinition> {
    DEFINITIONS.iter().find(|candidate| candidate.id() == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn generation_capabilities_are_explicit_and_known() {
        assert!(needs_generated_content("sentence-translation"));
        assert!(needs_generated_content("image-vocabulary"));
        assert!(DEFINITIONS.iter().all(|item| {
            needs_generated_content(item.id())
                == matches!(
                    item.id(),
                    "sentence-translation"
                        | "phrase-builder"
                        | "sentence-transformation"
                        | "image-vocabulary"
                        | "story-builder"
                        | "reading-comprehension"
                        | "conversation-practice"
                        | "dialogue-response"
                )
        }));
        assert!(!needs_generated_content("matching"));
        assert!(!needs_generated_content("fill-blank"));
        assert!(!needs_generated_content("audio-dictation"));
        assert!(!needs_generated_content("spot-mistake"));
        assert_eq!(
            SPOT_MISTAKE.verdict_authority,
            VerdictAuthority::PracticeOnly
        );
        assert_eq!(SPEAKING.verdict_authority, VerdictAuthority::PracticeOnly);
    }

    #[test]
    fn endless_compatibility_covers_only_implemented_repeatable_hosts() {
        for id in PRACTICE_PLAYLIST_ORDER {
            assert_eq!(
                supports_endless_session_host(id),
                matches!(
                    id,
                    "matching"
                        | "multiple-choice"
                        | "type"
                        | "character-builder"
                        | "word-mosaics"
                        | "character-hunt"
                        | "speaking"
                        | "write-hanzi"
                )
            );
        }
        assert!(!supports_endless_session_host("fill-blank"));
        assert!(!supports_endless_session_host("not-an-exercise"));
    }

    #[test]
    fn catalogue_contract_requires_exact_identity_version_and_renderer_kind() {
        assert!(MATCHING.accepts_catalogue_contract("matching", "matching", 1, false));
        assert!(!MATCHING.accepts_catalogue_contract("matching", "matching", 1, true));
        assert!(!MATCHING.accepts_catalogue_contract("matching", "matching", 2, false));
        assert!(!MATCHING.accepts_catalogue_contract("other", "matching", 1, false));
        assert!(!MATCHING.accepts_catalogue_contract("matching", "type", 1, false));
        assert!(WRITE_HANZI.accepts_catalogue_contract("write-hanzi", "write-hanzi", 1, true));
        assert!(!WRITE_HANZI.accepts_catalogue_contract("write-hanzi", "write-hanzi", 1, false));
        assert!(BUILD_HANZI.accepts_catalogue_contract("build-hanzi", "build-hanzi", 1, true));
        assert!(!BUILD_HANZI.accepts_catalogue_contract("build-hanzi", "build-hanzi", 1, false));
    }

    #[test]
    fn definitions_are_unique_versioned_and_have_ai_visible_contracts() {
        let mut ids = HashSet::new();
        for item in DEFINITIONS {
            assert!(ids.insert(item.id()));
            assert!(item.version > 0);
            assert!(!item.description.is_empty());
            assert!(!item.visible_input_contract.is_empty());
            assert!(!item.learner_output_contract.is_empty());
            assert!(item.learner_instructions().contains(item.id()));
            assert!(!item.learner_instructions().contains("correct_id"));
            assert!(definition(item.id()).is_some());
        }
    }
}

#[cfg(test)]
mod playlist_tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_exercise_has_exactly_one_playlist_position() {
        let unique = PRACTICE_PLAYLIST_ORDER.into_iter().collect::<HashSet<_>>();
        assert_eq!(unique.len(), DEFINITIONS.len());
        assert!(
            DEFINITIONS
                .iter()
                .all(|definition| unique.contains(definition.id()))
        );
    }
    #[test]
    fn all_resumable_exercises_have_a_real_definition_and_preparation_class() {
        for id in PRACTICE_PLAYLIST_ORDER {
            assert!(definition(id).is_some());
            assert_eq!(
                needs_generated_content(id),
                matches!(
                    id,
                    "sentence-translation"
                        | "phrase-builder"
                        | "sentence-transformation"
                        | "image-vocabulary"
                        | "story-builder"
                        | "reading-comprehension"
                        | "conversation-practice"
                        | "dialogue-response"
                )
            );
        }
        assert!(!supports_resumable_session_host("not-a-real-exercise"));
    }

    #[test]
    fn resumable_host_capability_covers_generated_and_local_exercises() {
        assert!(
            DEFINITIONS
                .iter()
                .all(|definition| { supports_resumable_session_host(definition.id()) })
        );
        assert!(supports_resumable_session_host("speaking"));
        assert!(supports_resumable_session_host("listening-choice"));
        assert!(supports_resumable_session_host("matching"));
        assert!(supports_resumable_session_host("multiple-choice"));
        assert!(supports_resumable_session_host("character-hunt"));

        assert!(supports_resumable_session_host("image-vocabulary"));
        assert!(supports_resumable_session_host("sentence-translation"));
    }

    #[test]
    fn every_playlisted_exercise_has_a_unique_resumable_host_contract() {
        let mut visited = HashSet::new();
        for id in PRACTICE_PLAYLIST_ORDER {
            assert!(visited.insert(id), "duplicate playlist exercise {id}");
            assert!(definition(id).is_some());
            assert!(
                supports_resumable_session_host(id),
                "missing fixed session host for {id}"
            );
        }
        assert_eq!(visited.len(), DEFINITIONS.len());
    }

    #[test]
    fn exercise_catalog_keeps_unscored_modalities_unscored() {
        for id in ["speaking", "write-hanzi", "spot-mistake"] {
            assert_eq!(
                definition(id).unwrap().verdict_authority,
                VerdictAuthority::PracticeOnly
            );
            assert!(!definition(id).unwrap().accepts_scored_results());
        }
        for id in ["matching", "multiple-choice", "listening-choice"] {
            assert_eq!(
                definition(id).unwrap().verdict_authority,
                VerdictAuthority::Deterministic
            );
            assert!(definition(id).unwrap().accepts_scored_results());
        }
    }
}

#[cfg(test)]
mod service_requirement_tests {
    use super::*;

    #[test]
    fn generated_exercises_expose_their_actual_service_dependencies() {
        assert_eq!(
            required_external_services("sentence-translation"),
            &[ExternalService::AiText]
        );
        assert_eq!(
            required_external_services("image-vocabulary"),
            &[ExternalService::AiText, ExternalService::ImageGeneration]
        );
        assert!(required_external_services("matching").is_empty());
        assert_eq!(
            required_external_services("sentence-transformation"),
            &[ExternalService::AiText]
        );
        for id in ["fill-blank", "sentence-builder", "spot-mistake"] {
            assert!(required_external_services(id).is_empty());
        }
    }
}

#[cfg(test)]
mod presentation_tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn presentation_catalogue_is_complete_and_unambiguous() {
        let mut tabs = HashSet::new();
        let mut ranks = HashSet::new();
        for entry in DEFINITIONS {
            let p = entry.presentation;
            assert!(!p.title.is_empty() && !p.description.is_empty());
            assert!(tabs.insert(p.tab));
            assert!(ranks.insert(p.configuration_order));
            assert_eq!(configuration_tab(entry.id()), p.tab);
            assert_eq!(
                needs_generated_content(entry.id()),
                entry.external_services.contains(&ExternalService::AiText)
            );
        }
        assert_eq!(
            DEFINITIONS
                .iter()
                .filter(|entry| entry.presentation.quick)
                .count(),
            10
        );
    }
}
