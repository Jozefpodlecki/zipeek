pub const EXERCISES: [Exercise; 20] = [
    Exercise::Matching,
    Exercise::MultipleChoice,
    Exercise::Type,
    Exercise::CharacterBuilder,
    Exercise::WordMosaics,
    Exercise::SentenceBuilder,
    Exercise::ListeningChoice,
    Exercise::SentenceTranslation,
    Exercise::FillBlank,
    Exercise::AudioDictation,
    Exercise::CharacterHunt,
    Exercise::ImageVocabulary,
    Exercise::StoryBuilder,
    Exercise::ReadingComprehension,
    Exercise::ConversationPractice,
    Exercise::SentenceTransformation,
    Exercise::Speaking,
    Exercise::SpotMistake,
    Exercise::WriteHanzi,
    Exercise::DialogueResponse,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exercise {
    Matching,
    MultipleChoice,
    Type,
    CharacterBuilder,
    WordMosaics,
    SentenceBuilder,
    ListeningChoice,
    SentenceTranslation,
    FillBlank,
    AudioDictation,
    CharacterHunt,
    ImageVocabulary,
    StoryBuilder,
    ReadingComprehension,
    ConversationPractice,
    DialogueResponse,
    SentenceTransformation,
    Speaking,
    SpotMistake,
    WriteHanzi,
}

impl Exercise {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Matching => "matching",
            Self::MultipleChoice => "multiple-choice",
            Self::Type => "type",
            Self::CharacterBuilder => "character-builder",
            Self::WordMosaics => "word-mosaics",
            Self::SentenceBuilder => "sentence-builder",
            Self::ListeningChoice => "listening-choice",
            Self::SentenceTranslation => "sentence-translation",
            Self::FillBlank => "fill-blank",
            Self::AudioDictation => "audio-dictation",
            Self::CharacterHunt => "character-hunt",
            Self::ImageVocabulary => "image-vocabulary",
            Self::StoryBuilder => "story-builder",
            Self::ReadingComprehension => "reading-comprehension",
            Self::ConversationPractice => "conversation-practice",
            Self::DialogueResponse => "dialogue-response",
            Self::SentenceTransformation => "sentence-transformation",
            Self::Speaking => "speaking",
            Self::SpotMistake => "spot-mistake",
            Self::WriteHanzi => "write-hanzi",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Matching => "Matching",
            Self::MultipleChoice => "Multiple Choice",
            Self::Type => "Type the Answer",
            Self::CharacterBuilder => "Character Builder",
            Self::WordMosaics => "Word Mosaics",
            Self::SentenceBuilder => "Sentence Builder",
            Self::ListeningChoice => "Listening Choice",
            Self::SentenceTranslation => "Sentence Translation",
            Self::FillBlank => "Fill in the Blank",
            Self::AudioDictation => "Audio Dictation",
            Self::CharacterHunt => "Character Hunt",
            Self::ImageVocabulary => "Image Vocabulary",
            Self::StoryBuilder => "Story Builder",
            Self::ReadingComprehension => "Reading Comprehension",
            Self::ConversationPractice => "Conversation Practice",
            Self::DialogueResponse => "Complete the Chat",
            Self::SentenceTransformation => "Sentence Transformation",
            Self::Speaking => "Speaking Practice",
            Self::SpotMistake => "Spot the Mistake",
            Self::WriteHanzi => "Write Hanzi",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        EXERCISES
            .iter()
            .copied()
            .find(|exercise| exercise.slug() == slug)
    }

    pub const fn has_assessed_outcome(self) -> bool {
        matches!(
            self,
            Self::Matching
                | Self::MultipleChoice
                | Self::Type
                | Self::CharacterBuilder
                | Self::WordMosaics
                | Self::SentenceBuilder
                | Self::ListeningChoice
                | Self::SentenceTranslation
                | Self::FillBlank
                | Self::AudioDictation
                | Self::StoryBuilder
                | Self::ReadingComprehension
                | Self::ConversationPractice
                | Self::DialogueResponse
                | Self::SentenceTransformation
                | Self::SpotMistake
        )
    }

    pub const fn can_credit_recognition(self) -> bool {
        matches!(self, Self::Matching | Self::MultipleChoice)
    }
}
