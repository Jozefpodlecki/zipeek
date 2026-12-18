use std::collections::BTreeSet;
use std::error::Error as StdError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;
pub const ASSESSED_VISUAL_SEARCH_LIMIT: usize = 512;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssessedVisual {
    pub sense_id: u32,
    pub representation_id: String,
    pub subject: String,
    pub family_ids: Vec<String>,
    pub contextual: bool,
}

impl AssessedVisual {
    pub fn standalone(&self) -> bool {
        let checksum=|value: &str| value.len()==64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        self.sense_id > 0 && !self.contextual && checksum(&self.representation_id)
            && !self.subject.trim().is_empty() && self.subject.chars().count() <= 240
            && self.subject.split_whitespace().collect::<Vec<_>>().join(" ")==self.subject
            && !self.subject.chars().any(char::is_control) && !self.family_ids.is_empty()
            && self.family_ids.len()<=16 && self.family_ids.iter().all(|id| checksum(id))
            && self.family_ids.iter().collect::<BTreeSet<_>>().len()==self.family_ids.len()
    }
}

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisualWord {
    pub id: i32,
    pub hanzi: String,
    pub english: String,
    pub assessed: Option<AssessedVisual>,
}

impl VisualWord {
    pub fn subject(&self) -> &str {
        self.assessed.as_ref().map_or(self.english.as_str(), |visual| visual.subject.as_str())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageVocabularyOptions {
    pub grid_size: u8,
    pub correct_count: u8,
}

impl Default for ImageVocabularyOptions {
    fn default() -> Self {
        Self {
            grid_size: 3,
            correct_count: 4,
        }
    }
}

impl ImageVocabularyOptions {
    pub fn choice_count(self) -> usize {
        usize::from(self.grid_size).pow(2)
    }

    pub fn valid(self) -> bool {
        matches!(self.grid_size, 2..=4)
            && self.correct_count >= 1
            && usize::from(self.correct_count) < self.choice_count()
            && self.correct_count <= 4
    }

    pub fn with_grid(self, grid_size: u8) -> Self {
        if !(2..=4).contains(&grid_size) {
            return self;
        }
        let mut next = Self { grid_size, ..self };
        next.correct_count = next
            .correct_count
            .min((next.choice_count() - 1).min(4) as u8);
        next
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageQuestionMode {
    OneOfThree,
    SelectAll,
    Grid(ImageVocabularyOptions),
}

impl ImageQuestionMode {
    pub fn required_count(self) -> usize {
        match self {
            Self::OneOfThree => 1,
            Self::SelectAll => 2,
            Self::Grid(options) => usize::from(options.correct_count),
        }
    }

    pub fn valid_options_count(self, count: usize) -> bool {
        match self {
            Self::OneOfThree => count == 3,
            Self::SelectAll => (4..=6).contains(&count),
            Self::Grid(options) => options.valid() && count == options.choice_count(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageQuestion {
    pub mode: ImageQuestionMode,
    pub options: Vec<VisualWord>,
    pub correct_ids: BTreeSet<i32>,
    pub prompt: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageQuestionError {
    NotEnoughVisualWords,
    DuplicateWordId,
    InvalidSelection,
    InvalidQuestion,
    SearchBudgetExhausted,
}

impl Display for ImageQuestionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let text = match self {
            Self::NotEnoughVisualWords => {
                "Not enough distinct, visually depictable words in the selected vocabulary"
            }
            Self::DuplicateWordId => "The selected vocabulary contains duplicate word identifiers",
            Self::InvalidSelection => "Select valid picture answers before checking",
            Self::InvalidQuestion => "Generated image question is not internally consistent",
            Self::SearchBudgetExhausted => "Visual choice search reached its limit; the dictionary may contain further compatible depictions",
        };
        f.write_str(text)
    }
}

impl StdError for ImageQuestionError {}

impl ImageQuestion {
    pub fn validate(&self) -> Result<(), ImageQuestionError> {
        let ids = self
            .options
            .iter()
            .map(|word| word.id)
            .collect::<BTreeSet<_>>();
        if !self.mode.valid_options_count(self.options.len())
            || ids.len() != self.options.len()
            || self.correct_ids.len() != self.mode.required_count()
            || !self.correct_ids.is_subset(&ids)
            || self.options.iter().any(|word| {
                word.id <= 0
                    || word.hanzi.trim().is_empty()
                    || word.hanzi.chars().count() > 36
                    || word.english.trim().is_empty()
                    || word.english.chars().count() > 160
            })
            || self.prompt.trim().is_empty()
        {
            return Err(ImageQuestionError::InvalidQuestion);
        }
        Ok(())
    }

    pub fn grade(&self, selected: &BTreeSet<i32>) -> Result<bool, ImageQuestionError> {
        self.validate()?;
        if selected.is_empty()
            || (self.mode != ImageQuestionMode::SelectAll
                && selected.len() != self.mode.required_count())
            || selected
                .iter()
                .any(|id| !self.options.iter().any(|option| option.id == *id))
        {
            return Err(ImageQuestionError::InvalidSelection);
        }
        Ok(*selected == self.correct_ids)
    }
}

pub fn toggle_selection(
    selected: &BTreeSet<i32>,
    mode: ImageQuestionMode,
    id: i32,
) -> BTreeSet<i32> {
    if mode.required_count() == 1 {
        return BTreeSet::from([id]);
    }
    let mut next = selected.clone();
    if !next.remove(&id)
        && (mode == ImageQuestionMode::SelectAll || next.len() < mode.required_count())
    {
        next.insert(id);
    }
    next
}
