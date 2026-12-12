use crate::{Hsk3Level, HskLevel, PartOfSpeech};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExerciseMechanic {
    Matching,
    MultipleChoice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuizModality {
    Hanzi,
    Meaning,
    Pinyin,
    Audio,
    Image,
}

impl QuizModality {
    pub const ALL: [Self; 5] = [
        Self::Hanzi,
        Self::Meaning,
        Self::Pinyin,
        Self::Image,
        Self::Audio,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Hanzi => "Hanzi",
            Self::Meaning => "English",
            Self::Pinyin => "Pinyin",
            Self::Audio => "Audio",
            Self::Image => "Image",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuestionFormat {
    EnglishToPinyin,
    PinyinToHanzi,
    HanziToMeaning,
    MeaningToHanzi,
    MeaningToPinyin,
    HanziToPinyin,
    AudioToHanzi,
    AudioToMeaning,
    AudioToPinyin,
    HanziToAudio,
    MeaningToAudio,
    PinyinToAudio,
    PinyinToMeaning,
    HanziToImage,
    MeaningToImage,
    PinyinToImage,
    AudioToImage,
    ImageToHanzi,
    ImageToMeaning,
    ImageToPinyin,
    ImageToAudio,
}

impl QuestionFormat {
    pub const fn label(self) -> &'static str {
        match self {
            Self::EnglishToPinyin => "Meaning → Pinyin",
            Self::PinyinToHanzi => "Pinyin → Hanzi",
            Self::HanziToMeaning => "Hanzi → Meaning",
            Self::MeaningToHanzi => "Meaning → Hanzi",
            Self::MeaningToPinyin => "Meaning → Pinyin",
            Self::HanziToPinyin => "Hanzi → Pinyin",
            Self::AudioToHanzi => "Audio → Hanzi",
            Self::AudioToMeaning => "Audio → Meaning",
            Self::AudioToPinyin => "Audio → Pinyin",
            Self::HanziToAudio => "Hanzi → Audio",
            Self::MeaningToAudio => "Meaning → Audio",
            Self::PinyinToAudio => "Pinyin → Audio",
            Self::PinyinToMeaning => "Pinyin → Meaning",
            Self::HanziToImage => "Hanzi → Image",
            Self::MeaningToImage => "Meaning → Image",
            Self::PinyinToImage => "Pinyin → Image",
            Self::AudioToImage => "Audio → Image",
            Self::ImageToHanzi => "Image → Hanzi",
            Self::ImageToMeaning => "Image → Meaning",
            Self::ImageToPinyin => "Image → Pinyin",
            Self::ImageToAudio => "Image → Audio",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExerciseVariant {
    MatchingEnglishPinyin,
    MatchingPinyinHanzi,
    MatchingHanziMeaning,
    MatchingAudioHanzi,
    MatchingAudioMeaning,
    MultipleChoiceHanziMeaning,
    MultipleChoiceMeaningHanzi,
    MultipleChoiceMeaningPinyin,
    MultipleChoiceHanziPinyin,
    MultipleChoicePinyinHanzi,
    MultipleChoiceAudioHanzi,
    MultipleChoiceAudioMeaning,
    MultipleChoiceAudioPinyin,
    MultipleChoiceHanziAudio,
    MultipleChoiceMeaningAudio,
    MultipleChoicePinyinAudio,
    MultipleChoicePinyinMeaning,
    MultipleChoiceHanziImage,
    MultipleChoiceMeaningImage,
    MultipleChoicePinyinImage,
    MultipleChoiceAudioImage,
    MultipleChoiceImageHanzi,
    MultipleChoiceImageMeaning,
    MultipleChoiceImagePinyin,
    MultipleChoiceImageAudio,
}

impl ExerciseVariant {
    pub const ALL: [Self; 25] = [
        Self::MatchingEnglishPinyin,
        Self::MatchingPinyinHanzi,
        Self::MatchingHanziMeaning,
        Self::MatchingAudioHanzi,
        Self::MatchingAudioMeaning,
        Self::MultipleChoiceHanziMeaning,
        Self::MultipleChoiceMeaningHanzi,
        Self::MultipleChoiceMeaningPinyin,
        Self::MultipleChoiceHanziPinyin,
        Self::MultipleChoicePinyinHanzi,
        Self::MultipleChoiceAudioHanzi,
        Self::MultipleChoiceAudioMeaning,
        Self::MultipleChoiceAudioPinyin,
        Self::MultipleChoiceHanziAudio,
        Self::MultipleChoiceMeaningAudio,
        Self::MultipleChoicePinyinAudio,
        Self::MultipleChoicePinyinMeaning,
        Self::MultipleChoiceHanziImage,
        Self::MultipleChoiceMeaningImage,
        Self::MultipleChoicePinyinImage,
        Self::MultipleChoiceAudioImage,
        Self::MultipleChoiceImageHanzi,
        Self::MultipleChoiceImageMeaning,
        Self::MultipleChoiceImagePinyin,
        Self::MultipleChoiceImageAudio,
    ];

    pub const CANONICAL: [Self; 25] = [
        Self::MultipleChoiceHanziMeaning,
        Self::MultipleChoiceMeaningHanzi,
        Self::MultipleChoiceMeaningPinyin,
        Self::MatchingEnglishPinyin,
        Self::MatchingPinyinHanzi,
        Self::MatchingHanziMeaning,
        Self::MatchingAudioHanzi,
        Self::MatchingAudioMeaning,
        Self::MultipleChoiceHanziPinyin,
        Self::MultipleChoicePinyinHanzi,
        Self::MultipleChoiceAudioHanzi,
        Self::MultipleChoiceAudioMeaning,
        Self::MultipleChoiceAudioPinyin,
        Self::MultipleChoiceHanziAudio,
        Self::MultipleChoiceMeaningAudio,
        Self::MultipleChoicePinyinAudio,
        Self::MultipleChoicePinyinMeaning,
        Self::MultipleChoiceHanziImage,
        Self::MultipleChoiceMeaningImage,
        Self::MultipleChoicePinyinImage,
        Self::MultipleChoiceAudioImage,
        Self::MultipleChoiceImageHanzi,
        Self::MultipleChoiceImageMeaning,
        Self::MultipleChoiceImagePinyin,
        Self::MultipleChoiceImageAudio,
    ];

    pub const fn mechanic(self) -> ExerciseMechanic {
        match self {
            Self::MatchingEnglishPinyin
            | Self::MatchingPinyinHanzi
            | Self::MatchingHanziMeaning
            | Self::MatchingAudioHanzi
            | Self::MatchingAudioMeaning => ExerciseMechanic::Matching,
            Self::MultipleChoiceHanziMeaning
            | Self::MultipleChoiceMeaningHanzi
            | Self::MultipleChoiceMeaningPinyin
            | Self::MultipleChoiceHanziPinyin
            | Self::MultipleChoicePinyinHanzi
            | Self::MultipleChoiceAudioHanzi
            | Self::MultipleChoiceAudioMeaning
            | Self::MultipleChoiceAudioPinyin
            | Self::MultipleChoiceHanziAudio
            | Self::MultipleChoiceMeaningAudio
            | Self::MultipleChoicePinyinAudio
            | Self::MultipleChoicePinyinMeaning
            | Self::MultipleChoiceHanziImage
            | Self::MultipleChoiceMeaningImage
            | Self::MultipleChoicePinyinImage
            | Self::MultipleChoiceAudioImage
            | Self::MultipleChoiceImageHanzi
            | Self::MultipleChoiceImageMeaning
            | Self::MultipleChoiceImagePinyin
            | Self::MultipleChoiceImageAudio => ExerciseMechanic::MultipleChoice,
        }
    }

    pub const fn format(self) -> QuestionFormat {
        match self {
            Self::MatchingEnglishPinyin => QuestionFormat::EnglishToPinyin,
            Self::MatchingPinyinHanzi => QuestionFormat::PinyinToHanzi,
            Self::MatchingHanziMeaning | Self::MultipleChoiceHanziMeaning => {
                QuestionFormat::HanziToMeaning
            }
            Self::MatchingAudioHanzi => QuestionFormat::AudioToHanzi,
            Self::MatchingAudioMeaning => QuestionFormat::AudioToMeaning,
            Self::MultipleChoiceMeaningHanzi => QuestionFormat::MeaningToHanzi,
            Self::MultipleChoiceMeaningPinyin => QuestionFormat::MeaningToPinyin,
            Self::MultipleChoiceHanziPinyin => QuestionFormat::HanziToPinyin,
            Self::MultipleChoicePinyinHanzi => QuestionFormat::PinyinToHanzi,
            Self::MultipleChoiceAudioHanzi => QuestionFormat::AudioToHanzi,
            Self::MultipleChoiceAudioMeaning => QuestionFormat::AudioToMeaning,
            Self::MultipleChoiceAudioPinyin => QuestionFormat::AudioToPinyin,
            Self::MultipleChoiceHanziAudio => QuestionFormat::HanziToAudio,
            Self::MultipleChoiceMeaningAudio => QuestionFormat::MeaningToAudio,
            Self::MultipleChoicePinyinAudio => QuestionFormat::PinyinToAudio,
            Self::MultipleChoicePinyinMeaning => QuestionFormat::PinyinToMeaning,
            Self::MultipleChoiceHanziImage => QuestionFormat::HanziToImage,
            Self::MultipleChoiceMeaningImage => QuestionFormat::MeaningToImage,
            Self::MultipleChoicePinyinImage => QuestionFormat::PinyinToImage,
            Self::MultipleChoiceAudioImage => QuestionFormat::AudioToImage,
            Self::MultipleChoiceImageHanzi => QuestionFormat::ImageToHanzi,
            Self::MultipleChoiceImageMeaning => QuestionFormat::ImageToMeaning,
            Self::MultipleChoiceImagePinyin => QuestionFormat::ImageToPinyin,
            Self::MultipleChoiceImageAudio => QuestionFormat::ImageToAudio,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::MatchingAudioHanzi => "Audio → Hanzi",
            Self::MatchingAudioMeaning => "Audio → Meaning",
            _ => self.format().label(),
        }
    }

    pub const fn seed_token(self) -> &'static str {
        match self {
            Self::MatchingEnglishPinyin => "eng-pinyin",
            Self::MatchingPinyinHanzi => "pinyin-hanzi",
            Self::MatchingHanziMeaning => "hanzi-eng",
            Self::MatchingAudioHanzi => "audio-hanzi",
            Self::MatchingAudioMeaning => "audio-meaning",
            Self::MultipleChoiceHanziMeaning => "hanzi-to-meaning",
            Self::MultipleChoiceMeaningHanzi => "meaning-to-hanzi",
            Self::MultipleChoiceMeaningPinyin => "meaning-to-pinyin",
            Self::MultipleChoiceHanziPinyin => "hanzi-to-pinyin",
            Self::MultipleChoicePinyinHanzi => "pinyin-to-hanzi",
            Self::MultipleChoiceAudioHanzi => "audio-to-hanzi",
            Self::MultipleChoiceAudioMeaning => "audio-to-meaning",
            Self::MultipleChoiceAudioPinyin => "audio-to-pinyin",
            Self::MultipleChoiceHanziAudio => "hanzi-to-audio",
            Self::MultipleChoiceMeaningAudio => "meaning-to-audio",
            Self::MultipleChoicePinyinAudio => "pinyin-to-audio",
            Self::MultipleChoicePinyinMeaning => "pinyin-to-meaning",
            Self::MultipleChoiceHanziImage => "hanzi-to-image",
            Self::MultipleChoiceMeaningImage => "meaning-to-image",
            Self::MultipleChoicePinyinImage => "pinyin-to-image",
            Self::MultipleChoiceAudioImage => "audio-to-image",
            Self::MultipleChoiceImageHanzi => "image-to-hanzi",
            Self::MultipleChoiceImageMeaning => "image-to-meaning",
            Self::MultipleChoiceImagePinyin => "image-to-pinyin",
            Self::MultipleChoiceImageAudio => "image-to-audio",
        }
    }

    pub fn from_seed_token(token: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|variant| variant.seed_token() == token)
    }

    pub const fn is_mcq(self) -> bool {
        matches!(self.mechanic(), ExerciseMechanic::MultipleChoice)
    }

    pub const fn modalities(self) -> (QuizModality, QuizModality) {
        use QuizModality::{Audio, Hanzi, Image, Meaning, Pinyin};
        match self.format() {
            QuestionFormat::EnglishToPinyin | QuestionFormat::MeaningToPinyin => (Meaning, Pinyin),
            QuestionFormat::PinyinToHanzi => (Pinyin, Hanzi),
            QuestionFormat::HanziToMeaning => (Hanzi, Meaning),
            QuestionFormat::MeaningToHanzi => (Meaning, Hanzi),
            QuestionFormat::HanziToPinyin => (Hanzi, Pinyin),
            QuestionFormat::AudioToHanzi => (Audio, Hanzi),
            QuestionFormat::AudioToMeaning => (Audio, Meaning),
            QuestionFormat::AudioToPinyin => (Audio, Pinyin),
            QuestionFormat::HanziToAudio => (Hanzi, Audio),
            QuestionFormat::MeaningToAudio => (Meaning, Audio),
            QuestionFormat::PinyinToAudio => (Pinyin, Audio),
            QuestionFormat::PinyinToMeaning => (Pinyin, Meaning),
            QuestionFormat::HanziToImage => (Hanzi, Image),
            QuestionFormat::MeaningToImage => (Meaning, Image),
            QuestionFormat::PinyinToImage => (Pinyin, Image),
            QuestionFormat::AudioToImage => (Audio, Image),
            QuestionFormat::ImageToHanzi => (Image, Hanzi),
            QuestionFormat::ImageToMeaning => (Image, Meaning),
            QuestionFormat::ImageToPinyin => (Image, Pinyin),
            QuestionFormat::ImageToAudio => (Image, Audio),
        }
    }

    pub const fn requires_english(self) -> bool {
        let (prompt, answer) = self.modalities();
        matches!(prompt, QuizModality::Meaning | QuizModality::Image)
            || matches!(answer, QuizModality::Meaning | QuizModality::Image)
            || matches!(self, Self::MatchingAudioHanzi)
    }

    pub const fn needs_image(self) -> bool {
        let (prompt, answer) = self.modalities();
        matches!(prompt, QuizModality::Image) || matches!(answer, QuizModality::Image)
    }

    pub const fn needs_audio(self) -> bool {
        let (prompt, answer) = self.modalities();
        matches!(prompt, QuizModality::Audio) || matches!(answer, QuizModality::Audio)
    }
}

#[cfg(test)]
mod taxonomy_tests {
    use super::*;

    #[test]
    fn both_mechanics_share_the_same_hanzi_meaning_format() {
        assert_eq!(
            ExerciseVariant::MatchingHanziMeaning.format(),
            QuestionFormat::HanziToMeaning
        );
        assert_eq!(
            ExerciseVariant::MultipleChoiceHanziMeaning.format(),
            QuestionFormat::HanziToMeaning
        );
        assert_ne!(
            ExerciseVariant::MatchingHanziMeaning.mechanic(),
            ExerciseVariant::MultipleChoiceHanziMeaning.mechanic()
        );
        assert_eq!(
            ExerciseVariant::MatchingHanziMeaning.label(),
            ExerciseVariant::MultipleChoiceHanziMeaning.label()
        );
    }

    #[test]
    fn every_format_token_round_trips_without_accepting_unknown_formats() {
        for variant in ExerciseVariant::ALL {
            assert_eq!(
                ExerciseVariant::from_seed_token(variant.seed_token()),
                Some(variant)
            );
        }
        for invalid in ["", "hanzi-eng,eng-pinyin", "not-a-format", "HANZI-ENG"] {
            assert_eq!(ExerciseVariant::from_seed_token(invalid), None);
        }
    }

    #[test]
    fn every_variant_has_a_distinct_stable_token_and_valid_mechanic() {
        let tokens = ExerciseVariant::ALL.map(ExerciseVariant::seed_token);
        for (index, token) in tokens.iter().enumerate() {
            assert!(!token.is_empty());
            assert!(!tokens[..index].contains(token));
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FixedRounds {
    Five,
    #[default]
    Ten,
    Twenty,
}

impl FixedRounds {
    pub const fn count(self) -> u8 {
        match self {
            Self::Five => 5,
            Self::Ten => 10,
            Self::Twenty => 20,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PracticeMode {
    #[default]
    Endless,
    Fixed(FixedRounds),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PracticeFilter {
    pub level: HskLevel,
    pub part_of_speech: Vec<PartOfSpeech>,
}

impl Default for PracticeFilter {
    fn default() -> Self {
        Self {
            level: HskLevel::Hsk3(Hsk3Level::One),
            part_of_speech: Vec::new(),
        }
    }
}

impl PracticeFilter {
    pub fn pos_tokens(&self) -> String {
        let mut tokens: Vec<_> = self
            .part_of_speech
            .iter()
            .map(|value| value.as_str())
            .collect();
        tokens.sort_unstable();
        tokens.dedup();
        tokens.join(",")
    }
}
