#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExerciseId {
    WriteHanzi,
    BuildHanzi,
    Matching,
    MultipleChoice,
    SentenceTranslation,
    StoryBuilder,
    ReadingComprehension,
    ConversationPractice,
    DialogueResponse,
    Speaking,
    ListeningChoice,
    Type,
    CharacterBuilder,
    WordMosaics,
    CharacterHunt,
    FillBlank,
    AudioDictation,
    SentenceBuilder,
    SentenceTransformation,
    SpotMistake,
    PictureVocabulary,
    PhraseBuilder,
}

impl ExerciseId {
    pub const ALL: [Self; 22] = [
        Self::WriteHanzi,
        Self::BuildHanzi,
        Self::Matching,
        Self::MultipleChoice,
        Self::SentenceTranslation,
        Self::StoryBuilder,
        Self::ReadingComprehension,
        Self::ConversationPractice,
        Self::DialogueResponse,
        Self::Speaking,
        Self::ListeningChoice,
        Self::Type,
        Self::CharacterBuilder,
        Self::WordMosaics,
        Self::CharacterHunt,
        Self::FillBlank,
        Self::AudioDictation,
        Self::SentenceBuilder,
        Self::SentenceTransformation,
        Self::SpotMistake,
        Self::PictureVocabulary,
        Self::PhraseBuilder,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::WriteHanzi => "write-hanzi",
            Self::BuildHanzi => "build-hanzi",
            Self::Matching => "matching",
            Self::MultipleChoice => "multiple-choice",
            Self::SentenceTranslation => "sentence-translation",
            Self::StoryBuilder => "story-builder",
            Self::ReadingComprehension => "reading-comprehension",
            Self::ConversationPractice => "conversation-practice",
            Self::DialogueResponse => "dialogue-response",
            Self::Speaking => "speaking",
            Self::ListeningChoice => "listening-choice",
            Self::Type => "type",
            Self::CharacterBuilder => "character-builder",
            Self::WordMosaics => "word-mosaics",
            Self::CharacterHunt => "character-hunt",
            Self::FillBlank => "fill-blank",
            Self::AudioDictation => "audio-dictation",
            Self::SentenceBuilder => "sentence-builder",
            Self::SentenceTransformation => "sentence-transformation",
            Self::SpotMistake => "spot-mistake",
            Self::PictureVocabulary => "image-vocabulary",
            Self::PhraseBuilder => "phrase-builder",
        }
    }

    pub const fn config_tab(self) -> &'static str {
        match self {
            Self::SentenceTranslation => "translation",
            Self::ListeningChoice => "listening",
            Self::CharacterHunt => "hunt",
            Self::PictureVocabulary => "image",
            _ => self.key(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exercise_contract_has_unique_identities() {
        let ids = ExerciseId::ALL.map(ExerciseId::key);
        assert_eq!(
            ids.iter().collect::<std::collections::BTreeSet<_>>().len(),
            ids.len()
        );
        assert!(
            ExerciseId::ALL
                .iter()
                .all(|exercise| !exercise.config_tab().is_empty())
        );
    }
}
