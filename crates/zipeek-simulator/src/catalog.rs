#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Game {
    IconPairs,
    ProvinceQuest,
    TimeWeaver,
    ToneDetective,
    CloudMatch,
    Crosswords,
    ClassifierMarket,
    ListeningNavigator,
    SentenceRelay,
    MarketBargain,
    RadicalForge,
    DialogueQuest,
}

impl Game {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::IconPairs => "icon-pairs",
            Self::ProvinceQuest => "province-quest",
            Self::TimeWeaver => "time-weaver",
            Self::ToneDetective => "tone-detective",
            Self::CloudMatch => "cloud-match",
            Self::Crosswords => "crosswords",
            Self::ClassifierMarket => "classifier-market",
            Self::ListeningNavigator => "listening-navigator",
            Self::SentenceRelay => "sentence-relay",
            Self::MarketBargain => "market-bargain",
            Self::RadicalForge => "radical-forge",
            Self::DialogueQuest => "dialogue-quest",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::IconPairs => "Icon Pairs",
            Self::ProvinceQuest => "China Map Challenge",
            Self::TimeWeaver => "Time Weaver",
            Self::ToneDetective => "Tone Detective",
            Self::CloudMatch => "Cloud Match",
            Self::Crosswords => "Hanzi Crosswords",
            Self::ClassifierMarket => "Classifier Market",
            Self::ListeningNavigator => "Listening Navigator",
            Self::SentenceRelay => "Sentence Relay",
            Self::MarketBargain => "Market Bargain",
            Self::RadicalForge => "Radical Forge",
            Self::DialogueQuest => "Dialogue Quest",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        GAMES.iter().copied().find(|game| game.slug() == slug)
    }
}

use super::error::ScenarioConfigError;

pub const EXERCISES: [Exercise; 19] = [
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
];

pub const GAMES: [Game; 12] = [
    Game::IconPairs,
    Game::ProvinceQuest,
    Game::TimeWeaver,
    Game::ToneDetective,
    Game::CloudMatch,
    Game::Crosswords,
    Game::ClassifierMarket,
    Game::ListeningNavigator,
    Game::SentenceRelay,
    Game::MarketBargain,
    Game::RadicalForge,
    Game::DialogueQuest,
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
            Self::SentenceTransformation => "sentence-transformation",
            Self::Speaking => "speaking",
            Self::SpotMistake => "spot-mistake",
            Self::WriteHanzi => "write-hanzi",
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
                | Self::SentenceTransformation
                | Self::SpotMistake
        )
    }

    pub const fn can_credit_recognition(self) -> bool {
        matches!(self, Self::Matching | Self::MultipleChoice)
    }
}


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
            Exercise::Matching
                | Exercise::MultipleChoice
                | Exercise::CharacterHunt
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
                | Exercise::SentenceTransformation
                | Exercise::SpotMistake
        )
    }

    fn success_threshold(exposure: usize) -> u64 {
        (38 + exposure.saturating_mul(11)).min(88) as u64
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivityDistribution {
    pub exercises: [u16; EXERCISES.len()],
    pub games: [u16; GAMES.len()],
}

impl Default for ActivityDistribution {
    fn default() -> Self {
        Self {
            exercises: [10; EXERCISES.len()],
            games: [10; GAMES.len()],
        }
    }
}

impl ActivityDistribution {
    pub fn validate(&self) -> Result<(), ScenarioConfigError> {
        if self.exercises.iter().all(|weight| *weight == 0) {
            return Err(ScenarioConfigError::NoPracticeActivities);
        }
        Ok(())
    }

    pub fn choose_exercise(&self, next: u64) -> Exercise {
        let index = weighted_index(&self.exercises, next).unwrap_or(0);
        EXERCISES[index]
    }

    pub fn choose_game(&self, next: u64) -> Option<Game> {
        weighted_index(&self.games, next).map(|index| GAMES[index])
    }

    pub fn recognition_weight(&self) -> u64 {
        EXERCISES
            .iter()
            .zip(self.exercises.iter())
            .filter(|(exercise, _)| exercise.can_credit_recognition())
            .map(|(_, weight)| u64::from(*weight))
            .sum()
    }

    pub fn supports<P: ActivityPolicy>(&self) -> bool {
        EXERCISES.iter().zip(self.exercises.iter()).any(|(exercise, weight)| {
            *weight > 0 && P::supports(*exercise)
        })
    }

    pub fn choose_for<P: ActivityPolicy>(&self, next: u64) -> Option<Exercise> {
        let total: u64 = EXERCISES
            .iter()
            .zip(self.exercises.iter())
            .filter(|(exercise, _)| P::supports(**exercise))
            .map(|(_, weight)| u64::from(*weight))
            .sum();
        if total == 0 {
            return None;
        }
        let mut draw = next % total;
        for (exercise, weight) in EXERCISES.iter().zip(self.exercises.iter()) {
            if !P::supports(*exercise) {
                continue;
            }
            if draw < u64::from(*weight) {
                return Some(*exercise);
            }
            draw -= u64::from(*weight);
        }
        None
    }

    pub fn choose_recognition(&self, next: u64) -> Exercise {
        let total = self.recognition_weight();
        let mut draw = next % total.max(1);
        for (exercise, weight) in EXERCISES.iter().zip(self.exercises.iter()) {
            if !exercise.can_credit_recognition() {
                continue;
            }
            if draw < u64::from(*weight) {
                return *exercise;
            }
            draw -= u64::from(*weight);
        }
        Exercise::Matching
    }
}

fn weighted_index<const N: usize>(weights: &[u16; N], next: u64) -> Option<usize> {
    let total: u64 = weights.iter().map(|value| u64::from(*value)).sum();
    if total == 0 {
        return None;
    }
    let mut draw = next % total;
    for (index, weight) in weights.iter().enumerate() {
        if draw < u64::from(*weight) {
            return Some(index);
        }
        draw -= u64::from(*weight);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn all_exercise_ids_are_distinct_and_registered() {
        let ids: BTreeSet<_> = EXERCISES.iter().map(|exercise| exercise.slug()).collect();
        assert_eq!(ids.len(), EXERCISES.len());
        assert!(EXERCISES.iter().filter(|exercise| exercise.can_credit_recognition()).all(|exercise| matches!(exercise, Exercise::Matching | Exercise::MultipleChoice)));
        assert!(EXERCISES.iter().all(|exercise| Exercise::from_slug(exercise.slug()) == Some(*exercise)));
        assert!(Exercise::from_slug("unknown").is_none());
    }

    #[test]
    fn every_game_id_round_trips_through_the_route() {
        for game in GAMES {
            assert_eq!(Game::from_slug(game.slug()), Some(game));
        }
    }

    #[test]
    fn recognition_selection_uses_activity_identity_not_positions() {
        let mut distribution = ActivityDistribution::default();
        distribution.exercises.fill(0);
        distribution.exercises[2] = 100;
        assert_eq!(distribution.recognition_weight(), 0);
        distribution.exercises[0] = 3;
        distribution.exercises[1] = 7;
        assert_eq!(distribution.recognition_weight(), 10);
        for draw in 0..10 {
            let selected = distribution.choose_recognition(draw);
            assert!(selected.can_credit_recognition());
            assert_eq!(selected, if draw < 3 { Exercise::Matching } else { Exercise::MultipleChoice });
        }
    }

    #[test]
    fn weighted_choice_does_not_select_zero_weight_activity() {
        let mut distribution = ActivityDistribution {
            exercises: [0; EXERCISES.len()],
            games: [0; GAMES.len()],
        };
        distribution.exercises[2] = 100;
        distribution.games[7] = 10;
        for draw in 0..100 {
            assert_eq!(distribution.choose_exercise(draw), Exercise::Type);
            assert_eq!(distribution.choose_game(draw), Some(Game::ListeningNavigator));
        }
    }
    #[test]
    fn subject_policies_exclude_incompatible_exercises() {
        assert!(GrammarPolicy::supports(Exercise::FillBlank));
        assert!(!GrammarPolicy::supports(Exercise::WriteHanzi));
        assert!(HanziPolicy::supports(Exercise::WriteHanzi));
        assert!(!HanziPolicy::supports(Exercise::SentenceTranslation));
        assert!(RadicalPolicy::supports(Exercise::CharacterHunt));
        assert!(!RadicalPolicy::supports(Exercise::AudioDictation));
    }

    #[test]
    fn weighted_subject_selection_respects_enabled_weights() {
        let mut distribution = ActivityDistribution::default();
        distribution.exercises.fill(0);
        distribution.exercises[EXERCISES.iter().position(|exercise| *exercise == Exercise::FillBlank).unwrap()] = 7;
        distribution.exercises[EXERCISES.iter().position(|exercise| *exercise == Exercise::WriteHanzi).unwrap()] = 9;
        assert_eq!(distribution.choose_for::<GrammarPolicy>(0), Some(Exercise::FillBlank));
        assert_eq!(distribution.choose_for::<HanziPolicy>(0), Some(Exercise::WriteHanzi));
        assert_eq!(distribution.choose_for::<RadicalPolicy>(0), None);
    }

    #[test]
    fn practice_success_improves_with_exposure_and_has_a_ceiling() {
        assert!(GrammarPolicy::success_threshold(0) < GrammarPolicy::success_threshold(3));
        assert_eq!(GrammarPolicy::success_threshold(usize::MAX), 88);
        assert_eq!(HanziPolicy::success_threshold(usize::MAX), 90);
    }

}
