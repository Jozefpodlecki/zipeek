mod interaction;
pub use interaction::{ConversationAction, ConversationState};

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

pub const MIN_PASSAGE_SENTENCES: u8 = 5;
pub const MAX_PASSAGE_SENTENCES: u8 = 10;
pub const MIN_DIALOGUE_TURNS: u8 = 5;
pub const MAX_DIALOGUE_TURNS: u8 = 10;
pub const MAX_GENERATED_PASSAGE_SENTENCES: usize = 16;
pub const MAX_GENERATED_DIALOGUE_TURNS: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenerationWarning {
    SentenceCount { requested: u8, actual: usize },
    GapCount { requested: u8, actual: usize },
    TurnCount { requested: u8, actual: usize },
    PinyinUnavailable { actual: usize },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValidationReport {
    pub warnings: Vec<GenerationWarning>,
}

impl ValidationReport {
    fn sentence_count(&mut self, requested: u8, actual: usize) {
        if usize::from(requested) != actual {
            self.warnings
                .push(GenerationWarning::SentenceCount { requested, actual });
        }
    }

    fn pinyin(&mut self, enabled: bool, actual: usize) {
        if enabled && actual > 0 {
            self.warnings
                .push(GenerationWarning::PinyinUnavailable { actual });
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoryPinyinVisibility {
    #[default]
    Never,
    AfterAnswering,
    Always,
}

impl StoryPinyinVisibility {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Never, "Never"),
        (Self::AfterAnswering, "After answering"),
        (Self::Always, "Always"),
    ];
    pub const fn visible(self, answered: bool) -> bool {
        match self {
            Self::Never => false,
            Self::AfterAnswering => answered,
            Self::Always => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NarrativeSettings {
    pub passage_sentences: u8,
    pub dialogue_turns: u8,
    pub story_gaps: u8,
    pub story_pinyin: StoryPinyinVisibility,
    pub reading_pinyin: bool,
    pub conversation_pinyin: bool,
    #[serde(default = "default_chat_choices")]
    pub chat_choices: u8,
}

fn default_chat_choices() -> u8 {
    3
}

impl Default for NarrativeSettings {
    fn default() -> Self {
        Self {
            passage_sentences: 7,
            dialogue_turns: 7,
            story_gaps: 3,
            story_pinyin: StoryPinyinVisibility::Never,
            reading_pinyin: false,
            conversation_pinyin: false,
            chat_choices: default_chat_choices(),
        }
    }
}

impl NarrativeSettings {
    pub fn set_passage_sentences(&mut self, count: u8) {
        if (MIN_PASSAGE_SENTENCES..=MAX_PASSAGE_SENTENCES).contains(&count) {
            self.passage_sentences = count;
            self.story_gaps = self.story_gaps.min(count);
        }
    }

    pub fn set_story_gaps(&mut self, count: u8) {
        if (2..=6.min(self.passage_sentences)).contains(&count) {
            self.story_gaps = count;
        }
    }

    pub fn set_dialogue_turns(&mut self, count: u8) {
        if (MIN_DIALOGUE_TURNS..=MAX_DIALOGUE_TURNS).contains(&count) {
            self.dialogue_turns = count;
        }
    }

    pub fn set_chat_choices(&mut self, count: u8) {
        if matches!(count, 2 | 3) {
            self.chat_choices = count;
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        if !(MIN_PASSAGE_SENTENCES..=MAX_PASSAGE_SENTENCES).contains(&self.passage_sentences) {
            return Err("Passage length must be 5 to 10 sentences");
        }
        if !(MIN_DIALOGUE_TURNS..=MAX_DIALOGUE_TURNS).contains(&self.dialogue_turns) {
            return Err("Dialogue length must be 5 to 10 turns");
        }
        if !matches!(self.chat_choices, 2 | 3) {
            return Err("Complete the Chat requires two or three replies");
        }
        if !(2..=6.min(self.passage_sentences)).contains(&self.story_gaps) {
            return Err("Story gap count must be 2 to 6 and no greater than passage length");
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoryGap {
    pub id: u8,
    pub sentence_index: u8,
    pub answer: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoryBuilder {
    pub sentences: Vec<String>,
    pub sentence_pinyin: Vec<String>,
    pub gaps: Vec<StoryGap>,
    pub word_bank: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadingQuestionType {
    MainIdea,
    CharacterAction,
    Circumstances,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadingComprehension {
    pub sentences: Vec<String>,
    pub sentence_pinyin: Vec<String>,
    pub question_type: ReadingQuestionType,
    pub question: String,
    pub choices: [String; 3],
    pub correct_index: u8,
    pub explanation: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DialogueTurn {
    pub speaker_text: String,
    pub speaker_pinyin: String,
    pub choices: [String; 3],
    pub correct_index: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConversationPractice {
    pub scenario: String,
    pub turns: Vec<DialogueTurn>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DialogueResponse {
    pub speaker_text: String,
    pub speaker_pinyin: String,
    pub choices: Vec<String>,
    pub correct_index: u8,
    pub correct_translation: String,
    pub explanation: String,
}

impl DialogueResponse {
    pub fn validate(&self, choice_count: u8) -> Result<(), &'static str> {
        if !matches!(choice_count, 2 | 3) || self.choices.len() != usize::from(choice_count) {
            return Err("Complete the Chat requires the configured number of replies");
        }
        self.validate_playable()
    }

    pub fn validate_playable(&self) -> Result<(), &'static str> {
        let valid_utterance = |text: &str| {
            valid_text(text, 200)
                && text.trim() == text
                && hanzi_count(text) > 0
                && !text.contains('_')
        };
        let normalize = |text: &str| {
            text.chars()
                .filter(|ch| ch.is_alphanumeric())
                .collect::<String>()
        };
        let distinct = self
            .choices
            .iter()
            .map(|text| normalize(text))
            .collect::<std::collections::BTreeSet<_>>();
        if !valid_utterance(&self.speaker_text)
            || !(2..=3).contains(&self.choices.len())
            || usize::from(self.correct_index) >= self.choices.len()
            || self.choices.iter().any(|text| !valid_utterance(text))
            || distinct.len() != self.choices.len()
            || !valid_text(&self.correct_translation, 400)
            || !valid_text(&self.explanation, 600)
            || (!self.speaker_pinyin.is_empty()
                && !valid_story_pinyin(&self.speaker_text, &self.speaker_pinyin))
        {
            return Err("Invalid Complete the Chat exchange");
        }
        Ok(())
    }
}

fn valid_text(text: &str, max_chars: usize) -> bool {
    !text.trim().is_empty()
        && text.chars().count() <= max_chars
        && !text.chars().any(char::is_control)
}

fn validate_sentences(sentences: &[String]) -> Result<(), &'static str> {
    if !(1..=MAX_GENERATED_PASSAGE_SENTENCES).contains(&sentences.len()) {
        return Err("The AI passage must contain 1 to 16 sentences");
    }
    if sentences.iter().any(|sentence| {
        !valid_text(sentence, 240)
            || sentence
                .trim_end()
                .chars()
                .last()
                .is_none_or(|ch| !matches!(ch, '。' | '！' | '？' | '!' | '?'))
    }) {
        return Err("The AI passage contains an invalid or unfinished sentence");
    }
    Ok(())
}

fn valid_choices(choices: &[String; 3], correct_index: u8) -> bool {
    correct_index < 3
        && choices.iter().all(|choice| valid_text(choice, 200))
        && choices
            .iter()
            .map(|choice| choice.trim())
            .collect::<BTreeSet<_>>()
            .len()
            == 3
}

pub fn is_story_hanzi(ch: char) -> bool {
    matches!(ch as u32, 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x323af)
}

fn hanzi_count(text: &str) -> usize {
    text.chars().filter(|ch| is_story_hanzi(*ch)).count()
}

pub fn valid_story_pinyin(sentence: &str, pinyin: &str) -> bool {
    let count = hanzi_count(sentence);
    count > 0
        && pinyin.chars().count() <= 2400
        && !pinyin.chars().any(char::is_control)
        && pinyin.split_whitespace().count() == count
        && pinyin.split_whitespace().all(|syllable| {
            (1..=8).contains(&syllable.chars().count())
                && syllable.chars().all(|ch| {
                    ch.is_ascii_alphabetic()
                        || matches!(
                            ch,
                            'ü' | 'Ü'
                                | 'ā'
                                | 'á'
                                | 'ǎ'
                                | 'à'
                                | 'ē'
                                | 'é'
                                | 'ě'
                                | 'è'
                                | 'ī'
                                | 'í'
                                | 'ǐ'
                                | 'ì'
                                | 'ō'
                                | 'ó'
                                | 'ǒ'
                                | 'ò'
                                | 'ū'
                                | 'ú'
                                | 'ǔ'
                                | 'ù'
                                | 'ǖ'
                                | 'ǘ'
                                | 'ǚ'
                                | 'ǜ'
                                | 'ń'
                                | 'ň'
                                | 'ǹ'
                                | 'ḿ'
                        )
                })
        })
}

pub fn aligned_pinyin(sentences: &[String], pinyin: Vec<String>) -> Vec<String> {
    if pinyin.len() != sentences.len() {
        return vec![String::new(); sentences.len()];
    }
    sentences
        .iter()
        .zip(pinyin)
        .map(|(sentence, reading)| {
            if valid_story_pinyin(sentence, &reading) {
                reading
            } else {
                String::new()
            }
        })
        .collect()
}

fn valid_optional_pinyin(sentences: &[String], pinyin: &[String]) -> bool {
    pinyin.len() == sentences.len()
        && sentences
            .iter()
            .zip(pinyin)
            .all(|(sentence, reading)| reading.is_empty() || valid_story_pinyin(sentence, reading))
}

impl StoryBuilder {
    pub fn grade(&self, selected: &[Option<usize>]) -> bool {
        self.gaps.iter().enumerate().all(|(index, gap)| {
            selected
                .get(index)
                .and_then(|selection| *selection)
                .and_then(|index| self.word_bank.get(index))
                == Some(&gap.answer)
        })
    }

    pub fn pinyin_for_sentence(&self, index: usize, reveal: bool) -> Option<String> {
        let pinyin = self.sentence_pinyin.get(index)?;
        if pinyin.is_empty() {
            return None;
        }
        if reveal {
            return Some(pinyin.clone());
        }
        let Some(gap) = self
            .gaps
            .iter()
            .find(|gap| usize::from(gap.sentence_index) == index)
        else {
            return Some(pinyin.clone());
        };
        let (before, _) = self.sentences.get(index)?.split_once("____")?;
        let start = hanzi_count(before);
        let end = start + hanzi_count(&gap.answer);
        let syllables = pinyin.split_whitespace().collect::<Vec<_>>();
        if end > syllables.len() {
            return None;
        }
        let mut masked = syllables[..start].to_vec();
        masked.push("____");
        masked.extend_from_slice(&syllables[end..]);
        Some(masked.join(" "))
    }

    pub fn validate_settings(&self, settings: NarrativeSettings) -> Result<(), &'static str> {
        self.validation_report(settings).map(|_| ())
    }

    pub fn validation_report(
        &self,
        settings: NarrativeSettings,
    ) -> Result<ValidationReport, &'static str> {
        settings.validate()?;
        self.validate_playable()?;
        let mut report = ValidationReport::default();
        report.sentence_count(settings.passage_sentences, self.sentences.len());
        if self.gaps.len() != usize::from(settings.story_gaps) {
            report.warnings.push(GenerationWarning::GapCount {
                requested: settings.story_gaps,
                actual: self.gaps.len(),
            });
        }
        report.pinyin(
            settings.story_pinyin != StoryPinyinVisibility::Never,
            self.sentence_pinyin
                .iter()
                .filter(|pinyin| pinyin.is_empty())
                .count(),
        );
        Ok(report)
    }

    pub fn validate(&self, expected_sentences: u8) -> Result<(), &'static str> {
        if !(MIN_PASSAGE_SENTENCES..=MAX_PASSAGE_SENTENCES).contains(&expected_sentences) {
            return Err("Invalid requested passage length");
        }
        self.validate_playable()
    }

    pub fn validate_playable(&self) -> Result<(), &'static str> {
        validate_sentences(&self.sentences)?;
        if !(1..=6).contains(&self.gaps.len())
            || self.word_bank.len() <= self.gaps.len()
            || self.word_bank.len() > 10
            || self
                .word_bank
                .iter()
                .any(|word| !valid_text(word, 16) || !word.chars().all(is_story_hanzi))
            || self.word_bank.iter().collect::<BTreeSet<_>>().len() != self.word_bank.len()
            || self
                .gaps
                .iter()
                .map(|gap| &gap.answer)
                .collect::<BTreeSet<_>>()
                .len()
                != self.gaps.len()
        {
            return Err(
                "Story Builder needs unique word-bank choices, a distractor and 1 to 6 gaps",
            );
        }
        let mut sentences_with_gaps = BTreeSet::new();
        for (position, gap) in self.gaps.iter().enumerate() {
            if usize::from(gap.id) != position
                || usize::from(gap.sentence_index) >= self.sentences.len()
                || !sentences_with_gaps.insert(gap.sentence_index)
                || self.sentences[usize::from(gap.sentence_index)]
                    .matches("____")
                    .count()
                    != 1
                || !self.word_bank.contains(&gap.answer)
            {
                return Err("Story Builder has an invalid gap or answer mapping");
            }
        }
        if self.sentences.iter().enumerate().any(|(index, sentence)| {
            sentence.contains("____") != sentences_with_gaps.contains(&(index as u8))
        }) {
            return Err("Story Builder has an unassigned gap");
        }
        if self.sentence_pinyin.len() != self.sentences.len()
            || self.sentences.iter().enumerate().any(|(index, sentence)| {
                let restored = match self
                    .gaps
                    .iter()
                    .find(|gap| usize::from(gap.sentence_index) == index)
                {
                    Some(gap) => sentence.replacen("____", &gap.answer, 1),
                    None => sentence.clone(),
                };
                !valid_text(&restored, 240)
                    || hanzi_count(&restored) == 0
                    || restored.contains('_')
                    || (!self.sentence_pinyin[index].is_empty()
                        && !valid_story_pinyin(&restored, &self.sentence_pinyin[index]))
            })
        {
            return Err("Story Builder pinyin must align one syllable per Hanzi");
        }
        Ok(())
    }
}

impl ReadingComprehension {
    pub fn validate(&self, expected_sentences: u8) -> Result<(), &'static str> {
        if !(MIN_PASSAGE_SENTENCES..=MAX_PASSAGE_SENTENCES).contains(&expected_sentences) {
            return Err("Invalid requested passage length");
        }
        self.validate_playable()
    }

    pub fn validate_playable(&self) -> Result<(), &'static str> {
        validate_sentences(&self.sentences)?;
        if self
            .sentences
            .iter()
            .any(|sentence| hanzi_count(sentence) == 0 || sentence.contains('_'))
            || !valid_text(&self.question, 200)
            || !valid_text(&self.explanation, 400)
            || !valid_choices(&self.choices, self.correct_index)
            || !valid_optional_pinyin(&self.sentences, &self.sentence_pinyin)
        {
            return Err(
                "Reading Comprehension needs one valid answer, three unique choices and aligned optional pinyin",
            );
        }
        Ok(())
    }

    pub fn validation_report(
        &self,
        settings: NarrativeSettings,
    ) -> Result<ValidationReport, &'static str> {
        settings.validate()?;
        self.validate_playable()?;
        let mut report = ValidationReport::default();
        report.sentence_count(settings.passage_sentences, self.sentences.len());
        report.pinyin(
            settings.reading_pinyin,
            self.sentence_pinyin
                .iter()
                .filter(|pinyin| pinyin.is_empty())
                .count(),
        );
        Ok(report)
    }
}

impl ConversationPractice {
    pub fn validate(&self, expected_turns: u8) -> Result<(), &'static str> {
        if !(MIN_DIALOGUE_TURNS..=MAX_DIALOGUE_TURNS).contains(&expected_turns) {
            return Err("Invalid requested dialogue length");
        }
        self.validate_playable()
    }

    pub fn validate_playable(&self) -> Result<(), &'static str> {
        if !valid_text(&self.scenario, 300)
            || !(1..=MAX_GENERATED_DIALOGUE_TURNS).contains(&self.turns.len())
            || self.turns.iter().any(|turn| {
                !valid_text(&turn.speaker_text, 200)
                    || hanzi_count(&turn.speaker_text) == 0
                    || !valid_choices(&turn.choices, turn.correct_index)
                    || (!turn.speaker_pinyin.is_empty()
                        && !valid_story_pinyin(&turn.speaker_text, &turn.speaker_pinyin))
            })
        {
            return Err("Conversation Practice needs 1 to 16 valid dialogue rounds");
        }
        Ok(())
    }

    pub fn validation_report(
        &self,
        settings: NarrativeSettings,
    ) -> Result<ValidationReport, &'static str> {
        settings.validate()?;
        self.validate_playable()?;
        let mut report = ValidationReport::default();
        if self.turns.len() != usize::from(settings.dialogue_turns) {
            report.warnings.push(GenerationWarning::TurnCount {
                requested: settings.dialogue_turns,
                actual: self.turns.len(),
            });
        }
        report.pinyin(
            settings.conversation_pinyin,
            self.turns
                .iter()
                .filter(|turn| turn.speaker_pinyin.is_empty())
                .count(),
        );
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sentences(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("第{i}句话。")).collect()
    }

    #[test]
    fn passage_size_is_bounded_and_configured_independently_from_dialogue() {
        for count in 5..=10 {
            assert!(validate_sentences(&sentences(count)).is_ok());
            assert!(validate_sentences(&sentences(count - 1)).is_ok());
        }
        assert!(
            NarrativeSettings {
                passage_sentences: 4,
                dialogue_turns: 7,
                ..NarrativeSettings::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            NarrativeSettings {
                passage_sentences: 10,
                dialogue_turns: 11,
                ..NarrativeSettings::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn distinguishes_invalid_sentence_from_wrong_count() {
        let mut passage = sentences(5);
        passage[4] = "________".into();
        assert_eq!(
            validate_sentences(&passage),
            Err("The AI passage contains an invalid or unfinished sentence")
        );
        assert_eq!(
            validate_sentences(&sentences(17)),
            Err("The AI passage must contain 1 to 16 sentences")
        );
    }

    #[test]
    fn story_rejects_reused_gap_answers_and_multiple_blanks() {
        let story = StoryBuilder {
            sentence_pinyin: vec![],
            sentences: vec![
                "我和____一起____去图书馆。".into(),
                "____，我和____一起去图书馆。".into(),
                "我和____一起____去图书馆。".into(),
                "____，我和____一起____去图书馆。".into(),
                "我和____一起____去图书馆。".into(),
            ],
            gaps: vec![
                StoryGap {
                    id: 0,
                    sentence_index: 0,
                    answer: "朋友".into(),
                },
                StoryGap {
                    id: 1,
                    sentence_index: 1,
                    answer: "今天".into(),
                },
                StoryGap {
                    id: 2,
                    sentence_index: 2,
                    answer: "学习".into(),
                },
                StoryGap {
                    id: 3,
                    sentence_index: 3,
                    answer: "朋友".into(),
                },
                StoryGap {
                    id: 4,
                    sentence_index: 4,
                    answer: "今天".into(),
                },
            ],
            word_bank: ["朋友", "今天", "学习", "昨天", "明天"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
        };
        assert!(story.validate(5).is_err());
    }

    #[test]
    fn story_requires_exact_gaps_and_distinct_wordbank() {
        let mut story = StoryBuilder {
            sentence_pinyin: vec![
                "tā měi tiān gōng zuò".into(),
                "dì jù huà".into(),
                "tā xǐ huān xué xí".into(),
                "dì jù huà".into(),
                "dì jù huà".into(),
            ],
            sentences: sentences(5),
            gaps: vec![
                StoryGap {
                    id: 0,
                    sentence_index: 0,
                    answer: "工作".into(),
                },
                StoryGap {
                    id: 1,
                    sentence_index: 2,
                    answer: "学习".into(),
                },
            ],
            word_bank: vec!["工作".into(), "学习".into(), "天气".into()],
        };
        story.sentences[0] = "他每天____。".into();
        story.sentences[2] = "她喜欢____。".into();
        assert!(story.validate(5).is_ok());
        assert_eq!(
            story.pinyin_for_sentence(0, false).as_deref(),
            Some("tā měi tiān ____")
        );
        assert_eq!(
            story.pinyin_for_sentence(0, true).as_deref(),
            Some("tā měi tiān gōng zuò")
        );
        assert_eq!(
            story
                .validation_report(NarrativeSettings {
                    passage_sentences: 5,
                    story_gaps: 3,
                    ..Default::default()
                })
                .unwrap()
                .warnings,
            vec![GenerationWarning::GapCount {
                requested: 3,
                actual: 2
            }]
        );
        assert!(
            story
                .validate_settings(NarrativeSettings {
                    passage_sentences: 5,
                    story_gaps: 2,
                    ..Default::default()
                })
                .is_ok()
        );
        story.word_bank[2] = "工作".into();
        assert!(story.validate(5).is_err());
    }

    #[test]
    fn reading_has_three_unique_answers_and_valid_key() {
        let mut reading = ReadingComprehension {
            sentences: sentences(6),
            sentence_pinyin: vec![String::new(); 6],
            question_type: ReadingQuestionType::Circumstances,
            question: "为什么他迟到了？".into(),
            choices: ["下雨了".into(), "起床晚了".into(), "他不想去".into()],
            correct_index: 0,
            explanation: "故事提到下雨。".into(),
        };
        assert!(reading.validate(6).is_ok());
        reading.correct_index = 3;
        assert!(reading.validate(6).is_err());
    }

    #[test]
    fn dialogue_has_configured_number_of_turns() {
        let turn = DialogueTurn {
            speaker_pinyin: String::new(),
            speaker_text: "你好，你想喝什么？".into(),
            choices: ["我要茶".into(), "我不认识".into(), "昨天晚上".into()],
            correct_index: 0,
        };
        let conversation = ConversationPractice {
            scenario: "在茶馆".into(),
            turns: vec![turn; 7],
        };
        assert!(conversation.validate(7).is_ok());
        assert_eq!(
            conversation
                .validation_report(NarrativeSettings {
                    dialogue_turns: 10,
                    ..Default::default()
                })
                .unwrap()
                .warnings,
            vec![GenerationWarning::TurnCount {
                requested: 10,
                actual: 7
            }]
        );
    }
}
