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

pub fn is_quick_exercise(id: &str) -> bool {
    definition(id).is_some_and(|entry| entry.presentation.quick)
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExerciseDefinition {
    pub id: &'static str,
    pub version: u32,
    pub presentation: ExercisePresentation,
    pub material: MaterialCapability,
    pub external_services: &'static [ExternalService],
    pub description: &'static str,
    pub visible_input_contract: &'static str,
    pub learner_output_contract: &'static str,
    pub verdict_authority: VerdictAuthority,
}

impl ExerciseDefinition {
    pub fn accepts_scored_results(&self) -> bool {
        self.verdict_authority != VerdictAuthority::PracticeOnly
    }

    pub fn learner_instructions(&self) -> String {
        format!(
            "Exercise: {} (v{})\nDescription: {}\nVisible input: {}\nExpected answer: {}\nReturn only the expected answer; do not grade your own response.",
            self.id,
            self.version,
            self.description,
            self.visible_input_contract,
            self.learner_output_contract,
        )
    }
}

pub const MATCHING: ExerciseDefinition = ExerciseDefinition {
    id: "matching",
    presentation: ExercisePresentation {
        title: "Matching",
        description: "Pair Chinese words with meanings or readings.",
        icon: ExerciseIcon::Shuffle,
        tab: "matching",
        category: ExerciseCategory::Vocabulary,
        quick: true,
        configuration_order: 0,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Match each visible Chinese vocabulary tile to its corresponding meaning. Each tile may be used once.",
    visible_input_contract: "Visible left and right tiles have independent side-local IDs (L0, R0, etc.) and display text. Hidden matches and shared word IDs are never provided.",
    learner_output_contract: "JSON object with pairs: an array of {left_id, right_id} objects. IDs must refer to visible side-local tiles, without duplicates.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const MULTIPLE_CHOICE: ExerciseDefinition = ExerciseDefinition {
    id: "multiple-choice",
    presentation: ExercisePresentation {
        title: "Multiple choice",
        description: "Choose the correct word or reading.",
        icon: ExerciseIcon::GraduationCap,
        tab: "multiple-choice",
        category: ExerciseCategory::Vocabulary,
        quick: true,
        configuration_order: 1,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Choose the single correct vocabulary option for the displayed prompt.",
    visible_input_contract: "A prompt and candidate options, each with a stable visible ID; no correct option is marked.",
    learner_output_contract: "JSON object with selected_id: the ID of one visible option.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const SENTENCE_TRANSLATION: ExerciseDefinition = ExerciseDefinition {
    id: "sentence-translation",
    presentation: ExercisePresentation {
        title: "Sentence translation",
        description: "Translate generated sentences with a word bank.",
        icon: ExerciseIcon::Languages,
        tab: "translation",
        category: ExerciseCategory::Sentences,
        quick: false,
        configuration_order: 2,
    },
    material: MaterialCapability::Translation,
    external_services: &[ExternalService::AiText],
    version: 2,
    description: "Translate the displayed sentence between Mandarin and English by ordering target-language word-bank tiles. The direction is set by the exercise instance.",
    visible_input_contract: "An explicit source and target language, a source sentence, and shuffled target-language tiles with distinct IDs, including repeated words. The hidden solution is not shown.",
    learner_output_contract: "JSON object with selected_ids: an ordered array of visible target-language tile IDs. Use each required tile exactly once.",
    verdict_authority: VerdictAuthority::TranslationEvaluator,
};

pub const PHRASE_BUILDER: ExerciseDefinition = ExerciseDefinition {
    id: "phrase-builder",
    presentation: ExercisePresentation {
        title: "Phrase Builder",
        description: "Build natural Mandarin word combinations from shuffled tiles.",
        icon: ExerciseIcon::Puzzle,
        tab: "phrase-builder",
        category: ExerciseCategory::Vocabulary,
        quick: false,
        configuration_order: 21,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[ExternalService::AiText],
    version: 1,
    description: "Construct the Mandarin phrase matching the English lexical cue. Leave distractors unused.",
    visible_input_contract: "An English phrase cue, optional target and reading hints, and shuffled Hanzi or word tiles with distinct occurrence IDs.",
    learner_output_contract: "JSON object with selected_ids: an ordered array of distinct visible tile IDs. Leave irrelevant tiles unused.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const LISTENING_CHOICE: ExerciseDefinition = ExerciseDefinition {
    id: "listening-choice",
    presentation: ExercisePresentation {
        title: "Listening choice",
        description: "Hear Mandarin audio and choose the correct Hanzi.",
        icon: ExerciseIcon::Volume2,
        tab: "listening",
        category: ExerciseCategory::Listening,
        quick: true,
        configuration_order: 7,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Choose the vocabulary response corresponding to the heard audio.",
    visible_input_contract: "Audio content and labeled candidate IDs; text transcript and hidden answer must not be disclosed to the learner.",
    learner_output_contract: "JSON object with selected_id: the ID of one visible candidate.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const SPEAKING: ExerciseDefinition = ExerciseDefinition {
    id: "speaking",
    presentation: ExercisePresentation {
        title: "Pronunciation",
        description: "Record, replay, and improve your Mandarin pronunciation.",
        icon: ExerciseIcon::Mic,
        tab: "speaking",
        category: ExerciseCategory::Listening,
        quick: true,
        configuration_order: 6,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 2,
    description: "Record, replay, and improve Mandarin pronunciation without automated scoring.",
    visible_input_contract: "Pronunciation practice context and a local microphone recorder; no simulated scoring verdict.",
    learner_output_contract: "Optional local speech recording for replay and self-comparison, never treated as verified acoustic assessment.",
    verdict_authority: VerdictAuthority::PracticeOnly,
};

pub const IMAGE_VOCABULARY: ExerciseDefinition = ExerciseDefinition {
    id: "image-vocabulary",
    presentation: ExercisePresentation {
        title: "Picture vocabulary",
        description: "Recognize words in an approved generated image.",
        icon: ExerciseIcon::Image,
        tab: "image",
        category: ExerciseCategory::Vocabulary,
        quick: false,
        configuration_order: 8,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[ExternalService::AiText, ExternalService::ImageGeneration],
    version: 1,
    description: "Identify vocabulary from a reviewed generated picture.",
    visible_input_contract: "An approved image and visible Chinese candidate IDs; hidden correct IDs are not supplied.",
    learner_output_contract: "JSON object with selected_ids: chosen visible candidate IDs.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const CHARACTER_HUNT: ExerciseDefinition = ExerciseDefinition {
    id: "character-hunt",
    presentation: ExercisePresentation {
        title: "Character Hunt",
        description: "Find real Chinese words by joining 2–3 Hanzi in a grid.",
        icon: ExerciseIcon::Grid,
        tab: "hunt",
        category: ExerciseCategory::Vocabulary,
        quick: true,
        configuration_order: 9,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Find dictionary words by selecting two or three Hanzi from a grid. Matched tiles are removed from play.",
    visible_input_contract: "A shuffled grid of 2–3-character word fragments, completed cells and a difficulty-dependent board size. Hidden target groupings are not shown.",
    learner_output_contract: "An ordered sequence of two or three visible tile indices forming a dictionary-backed word.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const TYPE_EXERCISE: ExerciseDefinition = ExerciseDefinition {
    id: "type",
    presentation: ExercisePresentation {
        title: "Type exercise",
        description: "Type pinyin, Hanzi, or a dictionary meaning using configurable prompts.",
        icon: ExerciseIcon::Keyboard,
        tab: "type",
        category: ExerciseCategory::Characters,
        quick: true,
        configuration_order: 10,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Type a configured Pinyin, Hanzi, or dictionary meaning answer for a vocabulary cue.",
    visible_input_contract: "A configured Hanzi, Pinyin, or English-meaning cue; the requested answer remains hidden until checking unless hints are enabled.",
    learner_output_contract: "A typed answer in the configured representation, assessed against the selected dictionary word.",
    verdict_authority: VerdictAuthority::Deterministic,
};
pub const CHARACTER_BUILDER: ExerciseDefinition = ExerciseDefinition {
    id: "character-builder",
    presentation: ExercisePresentation {
        title: "Character builder",
        description: "Arrange Hanzi tiles to form a word.",
        icon: ExerciseIcon::Layers,
        tab: "character-builder",
        category: ExerciseCategory::Characters,
        quick: true,
        configuration_order: 11,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Build the Chinese word corresponding to the displayed English meaning from character tiles.",
    visible_input_contract: "An English meaning, empty character slots and a shuffled bank containing all target characters and distractors.",
    learner_output_contract: "An ordered selection of character tile indices.",
    verdict_authority: VerdictAuthority::Deterministic,
};
pub const WORD_MOSAICS: ExerciseDefinition = ExerciseDefinition {
    id: "word-mosaics",
    presentation: ExercisePresentation {
        title: "Word mosaics",
        description: "Match Chinese words with their meanings.",
        icon: ExerciseIcon::LayoutGrid,
        tab: "word-mosaics",
        category: ExerciseCategory::Vocabulary,
        quick: true,
        configuration_order: 12,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Match Chinese vocabulary tiles to their English meanings until the mosaic is cleared.",
    visible_input_contract: "Shuffled Chinese and English tiles for several dictionary words, without visible correspondence.",
    learner_output_contract: "Selected pairs of tile indices.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const FILL_BLANK: ExerciseDefinition = ExerciseDefinition {
    id: "fill-blank",
    presentation: ExercisePresentation {
        title: "Fill in the Blank",
        description: "Complete an authored sentence with the missing Chinese word or grammar particle.",
        icon: ExerciseIcon::FileText,
        tab: "fill-blank",
        category: ExerciseCategory::Sentences,
        quick: false,
        configuration_order: 13,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Complete an authored Chinese sentence by supplying the missing Hanzi.",
    visible_input_contract: "A sentence with one missing span and an English context cue; the accepted answer is hidden.",
    learner_output_contract: "A Chinese character or word typed into the missing span.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const AUDIO_DICTATION: ExerciseDefinition = ExerciseDefinition {
    id: "audio-dictation",
    presentation: ExercisePresentation {
        title: "Audio Dictation",
        description: "Listen to Mandarin and type what you hear in Chinese characters.",
        icon: ExerciseIcon::Headphones,
        tab: "audio-dictation",
        category: ExerciseCategory::Listening,
        quick: false,
        configuration_order: 14,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Listen to Mandarin speech and transcribe the hidden Chinese sentence.",
    visible_input_contract: "Mandarin audio playback controls without a visible transcript.",
    learner_output_contract: "Hanzi transcript typed after listening; no microphone required.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const SENTENCE_BUILDER: ExerciseDefinition = ExerciseDefinition {
    id: "sentence-builder",
    presentation: ExercisePresentation {
        title: "Sentence Builder",
        description: "Arrange authored Chinese phrase tiles into a natural sentence.",
        icon: ExerciseIcon::Layers,
        tab: "sentence-builder",
        category: ExerciseCategory::Sentences,
        quick: false,
        configuration_order: 15,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Reorder authored Chinese word or phrase tiles into a natural sentence.",
    visible_input_contract: "An English meaning and a shuffled bank of Chinese phrases with distinct tile IDs; approved solutions remain hidden.",
    learner_output_contract: "An ordered list of unique visible tile IDs using every tile exactly once.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const SENTENCE_TRANSFORMATION: ExerciseDefinition = ExerciseDefinition {
    id: "sentence-transformation",
    presentation: ExercisePresentation {
        title: "Sentence Transformation",
        description: "Rewrite an AI-generated sentence using a target Chinese grammar pattern and word-bank tiles.",
        icon: ExerciseIcon::Pencil,
        tab: "sentence-transformation",
        category: ExerciseCategory::Sentences,
        quick: false,
        configuration_order: 16,
    },
    material: MaterialCapability::Transformation,
    external_services: &[ExternalService::AiText],
    version: 2,
    description: "Rewrite an AI-generated Mandarin sentence using a specified grammar construction and a word bank with possible distractors.",
    visible_input_contract: "The original sentence, target grammar construction, task instruction, and shuffled Chinese tile IDs. Approved alternatives are hidden until checking.",
    learner_output_contract: "An ordered subset of unique visible tile IDs; validated model-provided variants are accepted.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const SPOT_MISTAKE: ExerciseDefinition = ExerciseDefinition {
    id: "spot-mistake",
    presentation: ExercisePresentation {
        title: "Spot the Mistake",
        description: "Identify a grammar mistake in an authored sentence and type a valid replacement.",
        icon: ExerciseIcon::Search,
        tab: "spot-mistake",
        category: ExerciseCategory::Sentences,
        quick: false,
        configuration_order: 17,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Find an incorrect phrase in an authored Mandarin sentence, then type a valid replacement.",
    visible_input_contract: "An English meaning and a segmented Chinese sentence. Neither the mistaken span nor the correction is revealed before checking.",
    learner_output_contract: "A selected span index and a typed Hanzi replacement; detection and repair are evaluated separately.",
    verdict_authority: VerdictAuthority::PracticeOnly,
};

pub const BUILD_HANZI: ExerciseDefinition = ExerciseDefinition {
    id: "build-hanzi",
    presentation: ExercisePresentation {
        title: "Build Hanzi",
        description: "Assemble missing Hanzi from their spatial components.",
        icon: ExerciseIcon::Puzzle,
        tab: "build-hanzi",
        category: ExerciseCategory::Characters,
        quick: true,
        configuration_order: 19,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Assemble the missing Hanzi in a vocabulary word from spatial component tiles.",
    visible_input_contract: "Meaning, pinyin, masked word, spatial slots and shuffled component tiles.",
    learner_output_contract: "An ordered selection of distinct visible component tile indices.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const WRITE_HANZI: ExerciseDefinition = ExerciseDefinition {
    id: "write-hanzi",
    presentation: ExercisePresentation {
        title: "Write Hanzi",
        description: "Trace vocabulary characters in canonical stroke order.",
        icon: ExerciseIcon::Pencil,
        tab: "write-hanzi",
        category: ExerciseCategory::Characters,
        quick: true,
        configuration_order: 18,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Trace each character of a vocabulary word in canonical stroke order, with immediate geometric feedback.",
    visible_input_contract: "A vocabulary word, its reading, meaning, and canonical stroke reference for each character.",
    learner_output_contract: "Ordered pointer traces matched locally against the canonical character strokes; unverified geometry is never accepted as a completed exercise.",
    verdict_authority: VerdictAuthority::PracticeOnly,
};

pub const STORY_BUILDER: ExerciseDefinition = ExerciseDefinition {
    id: "story-builder",
    presentation: ExercisePresentation {
        title: "Story Builder",
        description: "Complete gaps in a 5 to 10 sentence AI-generated story.",
        icon: ExerciseIcon::BookOpen,
        tab: "story-builder",
        category: ExerciseCategory::Reading,
        quick: false,
        configuration_order: 3,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[ExternalService::AiText],
    version: 1,
    description: "Complete a 5 to 10 sentence AI-authored Mandarin story by selecting missing words from a word bank.",
    visible_input_contract: "A coherent ordered passage with numbered gaps and a shuffled bank of Chinese words; hidden solutions are excluded.",
    learner_output_contract: "One word-bank choice per gap; each choice may be used at most once.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const READING_COMPREHENSION: ExerciseDefinition = ExerciseDefinition {
    id: "reading-comprehension",
    presentation: ExercisePresentation {
        title: "Reading Comprehension",
        description: "Read 5 to 10 sentences and answer a contextual question.",
        icon: ExerciseIcon::FileText,
        tab: "reading-comprehension",
        category: ExerciseCategory::Reading,
        quick: false,
        configuration_order: 4,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[ExternalService::AiText],
    version: 1,
    description: "Read an AI-authored passage of 5 to 10 Mandarin sentences and answer a contextual question.",
    visible_input_contract: "Ordered story sentences, one question about topic, action or circumstances, and three unmarked options.",
    learner_output_contract: "The index of one of three visible answers.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const CONVERSATION_PRACTICE: ExerciseDefinition = ExerciseDefinition {
    id: "conversation-practice",
    presentation: ExercisePresentation {
        title: "Conversation Practice",
        description: "Choose replies in a 5 to 10 turn AI-generated dialogue.",
        icon: ExerciseIcon::MessageCircle,
        tab: "conversation-practice",
        category: ExerciseCategory::Listening,
        quick: false,
        configuration_order: 5,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[ExternalService::AiText],
    version: 1,
    description: "Choose replies in an AI-authored dialogue spanning 5 to 10 turns.",
    visible_input_contract: "A dialogue scenario, the current utterance, and three candidate replies.",
    learner_output_contract: "One reply index per conversational turn.",
    verdict_authority: VerdictAuthority::Deterministic,
};

pub const DIALOGUE_RESPONSE: ExerciseDefinition = ExerciseDefinition {
    id: "dialogue-response",
    presentation: ExercisePresentation {
        title: "Complete the Chat",
        description: "Choose the appropriate reply to an AI-generated conversational utterance.",
        icon: ExerciseIcon::MessageCircle,
        tab: "dialogue-response",
        category: ExerciseCategory::Listening,
        quick: false,
        configuration_order: 22,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[ExternalService::AiText],
    version: 1,
    description: "Complete one independent conversational exchange.",
    visible_input_contract: "One Mandarin utterance and two or three candidate replies.",
    learner_output_contract: "One reply index followed by contextual feedback.",
    verdict_authority: VerdictAuthority::Deterministic,
};

#[cfg(debug_assertions)]
pub const TEST_EXERCISE: ExerciseDefinition = ExerciseDefinition {
    id: "test-exercise",
    presentation: ExercisePresentation {
        title: "Test exercise",
        description: "Debug-only exercise.",
        icon: ExerciseIcon::Puzzle,
        tab: "test-exercise",
        category: ExerciseCategory::Vocabulary,
        quick: false,
        configuration_order: 20,
    },
    material: MaterialCapability::Vocabulary,
    external_services: &[],
    version: 1,
    description: "Debug-only simulated loading and dictionary-backed character hunt inside Practice sessions.",
    visible_input_contract: "A short loading exercise with a dictionary-backed optional character game.",
    learner_output_contract: "The exercise completes automatically after its configured duration and is not scored.",
    verdict_authority: VerdictAuthority::PracticeOnly,
};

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

#[cfg(not(debug_assertions))]
pub const PRACTICE_PLAYLIST_ORDER: [&str; 22] = [
    "matching",
    "multiple-choice",
    "type",
    "character-builder",
    "word-mosaics",
    "character-hunt",
    "listening-choice",
    "sentence-translation",
    "phrase-builder",
    "story-builder",
    "reading-comprehension",
    "conversation-practice",
    "dialogue-response",
    "speaking",
    "image-vocabulary",
    "fill-blank",
    "audio-dictation",
    "sentence-builder",
    "sentence-transformation",
    "spot-mistake",
    "write-hanzi",
    "build-hanzi",
];

#[cfg(debug_assertions)]
pub const PRACTICE_PLAYLIST_ORDER: [&str; 23] = [
    "matching",
    "multiple-choice",
    "type",
    "character-builder",
    "word-mosaics",
    "character-hunt",
    "listening-choice",
    "sentence-translation",
    "phrase-builder",
    "story-builder",
    "reading-comprehension",
    "conversation-practice",
    "dialogue-response",
    "speaking",
    "image-vocabulary",
    "fill-blank",
    "audio-dictation",
    "sentence-builder",
    "sentence-transformation",
    "spot-mistake",
    "write-hanzi",
    "build-hanzi",
    "test-exercise",
];

pub fn needs_generated_content(id: &str) -> bool {
    required_external_services(id).contains(&ExternalService::AiText)
}

pub fn supports_endless_session_host(id: &str) -> bool {
    matches!(
        id,
        "matching"
            | "multiple-choice"
            | "type"
            | "character-builder"
            | "word-mosaics"
            | "character-hunt"
    )
}

pub fn supports_resumable_session_host(id: &str) -> bool {
    (cfg!(debug_assertions) && id == "test-exercise")
        || matches!(
            id,
            "type"
                | "character-builder"
                | "word-mosaics"
                | "fill-blank"
                | "audio-dictation"
                | "sentence-builder"
                | "sentence-transformation"
                | "spot-mistake"
                | "write-hanzi"
                | "build-hanzi"
                | "speaking"
                | "listening-choice"
                | "matching"
                | "multiple-choice"
                | "character-hunt"
                | "sentence-translation"
                | "phrase-builder"
                | "image-vocabulary"
                | "story-builder"
                | "reading-comprehension"
                | "conversation-practice"
                | "dialogue-response"
        )
}

pub fn definition(id: &str) -> Option<&'static ExerciseDefinition> {
    DEFINITIONS.iter().find(|candidate| candidate.id == id)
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
            needs_generated_content(item.id)
                == matches!(
                    item.id,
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
                )
            );
        }
        assert!(!supports_endless_session_host("fill-blank"));
        assert!(!supports_endless_session_host("not-an-exercise"));
    }

    #[test]
    fn definitions_are_unique_versioned_and_have_ai_visible_contracts() {
        let mut ids = HashSet::new();
        for item in DEFINITIONS {
            assert!(ids.insert(item.id));
            assert!(item.version > 0);
            assert!(!item.description.is_empty());
            assert!(!item.visible_input_contract.is_empty());
            assert!(!item.learner_output_contract.is_empty());
            assert!(item.learner_instructions().contains(item.id));
            assert!(!item.learner_instructions().contains("correct_id"));
            assert!(definition(item.id).is_some());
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
                .all(|definition| unique.contains(definition.id))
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
                .all(|definition| { supports_resumable_session_host(definition.id) })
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
    use super::{ExternalService, required_external_services};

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
            assert_eq!(configuration_tab(entry.id), p.tab);
            assert_eq!(
                needs_generated_content(entry.id),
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
