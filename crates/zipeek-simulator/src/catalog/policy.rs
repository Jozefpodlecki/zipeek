use super::exercise::Exercise;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PracticeDomain {
    Vocabulary,
    Hanzi,
    Radical,
    Grammar,
}

impl PracticeDomain {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Vocabulary => "vocabulary",
            Self::Hanzi => "hanzi",
            Self::Radical => "radical",
            Self::Grammar => "grammar",
        }
    }
}

pub trait ActivityPolicy {
    const DOMAIN: PracticeDomain;

    fn supports(exercise: Exercise) -> bool;

    fn success_threshold(exposure: usize) -> u64;
}

pub struct VocabularyPolicy;
pub struct HanziPolicy;
pub struct RadicalPolicy;
pub struct GrammarPolicy;

impl ActivityPolicy for VocabularyPolicy {
    const DOMAIN: PracticeDomain = PracticeDomain::Vocabulary;

    fn supports(exercise: Exercise) -> bool {
        matches!(
            exercise,
            Exercise::Matching
                | Exercise::MultipleChoice
                | Exercise::Type
                | Exercise::WordMosaics
                | Exercise::ListeningChoice
                | Exercise::FillBlank
                | Exercise::AudioDictation
                | Exercise::ImageVocabulary
                | Exercise::Speaking
        )
    }

    fn success_threshold(exposure: usize) -> u64 {
        (52 + exposure.saturating_mul(8)).min(92) as u64
    }
}

impl ActivityPolicy for HanziPolicy {
    const DOMAIN: PracticeDomain = PracticeDomain::Hanzi;

    fn supports(exercise: Exercise) -> bool {
        matches!(
            exercise,
            Exercise::Matching
                | Exercise::MultipleChoice
                | Exercise::Type
                | Exercise::CharacterBuilder
                | Exercise::CharacterHunt
                | Exercise::WriteHanzi
        )
    }

    fn success_threshold(exposure: usize) -> u64 {
        (45 + exposure.saturating_mul(9)).min(90) as u64
    }
}

impl ActivityPolicy for RadicalPolicy {
    const DOMAIN: PracticeDomain = PracticeDomain::Radical;

    fn supports(exercise: Exercise) -> bool {
        matches!(
            exercise,
            Exercise::Matching | Exercise::MultipleChoice | Exercise::CharacterHunt
        )
    }

    fn success_threshold(exposure: usize) -> u64 {
        (50 + exposure.saturating_mul(10)).min(90) as u64
    }
}

impl ActivityPolicy for GrammarPolicy {
    const DOMAIN: PracticeDomain = PracticeDomain::Grammar;

    fn supports(exercise: Exercise) -> bool {
        matches!(
            exercise,
            Exercise::SentenceBuilder
                | Exercise::SentenceTranslation
                | Exercise::FillBlank
                | Exercise::StoryBuilder
                | Exercise::ReadingComprehension
                | Exercise::ConversationPractice
                | Exercise::DialogueResponse
                | Exercise::SentenceTransformation
                | Exercise::SpotMistake
        )
    }

    fn success_threshold(exposure: usize) -> u64 {
        38usize.saturating_add(exposure.saturating_mul(11)).min(88) as u64
    }
}
