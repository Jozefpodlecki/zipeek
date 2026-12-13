use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use zipeek_core::Word;
use zipeek_core::sentence_tiles::{TileMove, apply_tile_move};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhraseGranularity {
    #[default]
    Hanzi,
    Words,
    Mixed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhraseLayout {
    #[default]
    FreeForm,
    Slots,
    GroupedSlots,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhraseOptions {
    pub granularity: PhraseGranularity,
    pub layout: PhraseLayout,
    pub distractors: u8,
    pub show_target: bool,
    pub show_pinyin: bool,
    pub enable_hint: bool,
}

impl Default for PhraseOptions {
    fn default() -> Self {
        Self {
            granularity: PhraseGranularity::Hanzi,
            layout: PhraseLayout::FreeForm,
            distractors: 4,
            show_target: true,
            show_pinyin: false,
            enable_hint: true,
        }
    }
}

impl PhraseOptions {
    pub fn accepts(self, word: &Word) -> bool {
        is_hanzi(&word.simplified)
            && word.simplified.chars().count() <= 5
            && word
                .english
                .as_ref()
                .is_some_and(|meaning| !meaning.trim().is_empty())
    }

    pub fn valid(self) -> bool {
        matches!(self.distractors, 0 | 2 | 4 | 6 | 8)
    }

    pub fn assisted(self) -> bool {
        self.layout != PhraseLayout::FreeForm
            || self.granularity != PhraseGranularity::Hanzi
            || self.show_target
    }
}

fn is_hanzi_character(ch: char) -> bool {
    matches!(ch, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}')
}

pub fn is_hanzi(text: &str) -> bool {
    !text.is_empty() && text.chars().all(is_hanzi_character)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhraseDraft {
    pub phrase: String,
    pub segments: Vec<String>,
    pub meaning: String,
    pub distractors: Vec<String>,
}

impl PhraseDraft {
    pub fn answer_groups(&self, options: PhraseOptions) -> Vec<Vec<String>> {
        let whole_word = if options.granularity == PhraseGranularity::Mixed {
            self.segments
                .iter()
                .position(|segment| segment.chars().count() > 1)
        } else {
            None
        };
        self.segments
            .iter()
            .enumerate()
            .map(|(index, segment)| {
                if options.granularity == PhraseGranularity::Words || whole_word == Some(index) {
                    vec![segment.clone()]
                } else {
                    segment.chars().map(|ch| ch.to_string()).collect()
                }
            })
            .collect()
    }

    pub fn answer_tiles(&self, options: PhraseOptions) -> Vec<String> {
        self.answer_groups(options).into_iter().flatten().collect()
    }

    pub fn validate(&self, target: &str, options: PhraseOptions) -> Result<(), &'static str> {
        if !options.valid() || !is_hanzi(target) || target.chars().count() > 5 {
            return Err("Invalid phrase configuration or target");
        }
        if !is_hanzi(&self.phrase)
            || !(2..=12).contains(&self.phrase.chars().count())
            || !self.phrase.contains(target)
            || self.phrase == target
            || !(2..=6).contains(&self.segments.len())
            || self
                .segments
                .iter()
                .any(|part| !is_hanzi(part) || part.chars().count() > 5)
            || self.segments.concat() != self.phrase
        {
            return Err("The phrase must be a short Hanzi combination containing the target");
        }
        if self.meaning.trim().is_empty()
            || self.meaning.chars().count() > 160
            || self.meaning.chars().any(char::is_control)
            || self.meaning.chars().any(is_hanzi_character)
        {
            return Err("Invalid English phrase cue");
        }
        if options.granularity == PhraseGranularity::Mixed
            && !self
                .segments
                .iter()
                .any(|segment| segment.chars().count() > 1)
        {
            return Err("Mixed tiles require at least one multi-character word");
        }
        let correct = self.answer_tiles(options);
        let mut seen = BTreeSet::new();
        let max_chars = match options.granularity {
            PhraseGranularity::Hanzi => 1,
            PhraseGranularity::Words | PhraseGranularity::Mixed => 5,
        };
        if self.distractors.len() != usize::from(options.distractors)
            || self.distractors.iter().any(|tile| {
                !is_hanzi(tile)
                    || tile.chars().count() > max_chars
                    || correct.contains(tile)
                    || !seen.insert(tile)
            })
        {
            return Err("Invalid or duplicate distractor tiles");
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhraseChallenge {
    pub target: String,
    pub draft: PhraseDraft,
    pub options: PhraseOptions,
    pub readings: Vec<Option<String>>,
}

impl PhraseChallenge {
    pub fn validate(&self) -> Result<(), &'static str> {
        self.draft.validate(&self.target, self.options)?;
        if self.readings.len() != self.bank_len()
            || self.readings.iter().flatten().any(|reading| {
                reading.trim().is_empty()
                    || reading.chars().count() > 64
                    || reading.chars().any(char::is_control)
            })
        {
            return Err("Invalid phrase tile readings");
        }
        Ok(())
    }

    pub fn answer_len(&self) -> usize {
        self.draft
            .answer_groups(self.options)
            .iter()
            .map(Vec::len)
            .sum()
    }

    pub fn group_starts(&self) -> Vec<usize> {
        if self.options.layout != PhraseLayout::GroupedSlots {
            return Vec::new();
        }
        let mut offset = 0;
        self.draft
            .answer_groups(self.options)
            .iter()
            .map(|group| {
                let start = offset;
                offset += group.len();
                start
            })
            .skip(1)
            .collect()
    }

    pub fn bank_len(&self) -> usize {
        self.answer_len() + self.draft.distractors.len()
    }

    pub fn bank(&self, seed: u64) -> Vec<(String, Option<String>)> {
        let mut bank = self.draft.answer_tiles(self.options);
        bank.extend(self.draft.distractors.iter().cloned());
        let mut tiles = bank
            .into_iter()
            .zip(self.readings.iter().cloned())
            .collect::<Vec<_>>();
        let mut state = seed | 1;
        for index in (1..tiles.len()).rev() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            tiles.swap(index, (state % (index + 1) as u64) as usize);
        }
        tiles
    }

    pub fn answer_reading(&self) -> Option<String> {
        let readings = self.readings.get(..self.answer_len())?;
        let syllables = readings
            .iter()
            .map(Option::as_deref)
            .collect::<Option<Vec<_>>>()?;
        Some(syllables.join(" "))
    }

    pub fn accepts(&self, bank: &[String], selected: &[usize]) -> bool {
        if selected.is_empty() || selected.len() > bank.len() {
            return false;
        }
        let mut seen = BTreeSet::new();
        let mut answer = String::new();
        for &index in selected {
            let Some(tile) = bank.get(index) else {
                return false;
            };
            if !seen.insert(index) {
                return false;
            }
            answer.push_str(tile);
        }
        answer == self.draft.phrase
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhraseState {
    selected: Vec<usize>,
    verdict: Option<bool>,
    hint: Option<PhraseHint>,
    hint_count: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhraseHint {
    pub position: usize,
    pub text: String,
}

impl PhraseState {
    pub fn selected(&self) -> &[usize] {
        &self.selected
    }

    pub fn verdict(&self) -> Option<bool> {
        self.verdict
    }

    pub fn hint(&self) -> Option<&PhraseHint> {
        self.hint.as_ref()
    }

    pub fn hint_count(&self) -> u16 {
        self.hint_count
    }

    pub fn reveal_hint(&mut self, challenge: &PhraseChallenge, bank: &[String]) {
        if self.verdict.is_some() || !challenge.options.enable_hint || self.hint.is_some() {
            return;
        }
        let expected = challenge.draft.answer_tiles(challenge.options);
        let first_mismatch = expected.iter().enumerate().find(|(index, text)| {
            self.selected.get(*index).and_then(|tile| bank.get(*tile)) != Some(*text)
        });
        if let Some((position, text)) = first_mismatch {
            self.hint = Some(PhraseHint {
                position,
                text: text.clone(),
            });
            self.hint_count = self.hint_count.saturating_add(1);
        }
    }

    pub fn move_tile(&mut self, movement: TileMove, bank_len: usize, slots: Option<usize>) {
        if self.verdict.is_some() {
            return;
        }
        let next = apply_tile_move(&self.selected, bank_len, movement);
        if next != self.selected && slots.is_none_or(|limit| next.len() <= limit) {
            self.selected = next;
            self.hint = None;
        }
    }

    pub fn clear(&mut self) {
        if self.verdict.is_none() {
            self.selected.clear();
            self.hint = None;
        }
    }

    pub fn check(&mut self, challenge: &PhraseChallenge, bank: &[String]) {
        if self.verdict.is_none()
            && !self.selected.is_empty()
            && (challenge.options.layout == PhraseLayout::FreeForm
                || self.selected.len() == challenge.answer_len())
        {
            self.verdict = Some(challenge.accepts(bank, &self.selected));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        PhraseChallenge, PhraseDraft, PhraseGranularity, PhraseLayout, PhraseOptions, PhraseState,
    };
    use zipeek_core::sentence_tiles::TileMove;

    fn challenge() -> PhraseChallenge {
        PhraseChallenge {
            target: "训练".into(),
            draft: PhraseDraft {
                phrase: "训练模型".into(),
                segments: vec!["训练".into(), "模型".into()],
                meaning: "train a model".into(),
                distractors: vec!["狗".into(), "人".into()],
            },
            options: PhraseOptions {
                distractors: 2,
                ..PhraseOptions::default()
            },
            readings: vec![None; 6],
        }
    }

    #[test]
    fn answer_does_not_require_distractors() {
        let challenge = challenge();
        assert!(challenge.validate().is_ok());
        let bank = challenge
            .bank(42)
            .into_iter()
            .map(|(text, _)| text)
            .collect::<Vec<_>>();
        let selected = challenge
            .draft
            .phrase
            .chars()
            .map(|ch| {
                bank.iter()
                    .position(|text| text == &ch.to_string())
                    .unwrap()
            })
            .collect::<Vec<_>>();
        assert!(challenge.accepts(&bank, &selected));
        let mut extra = selected.clone();
        extra.push(bank.iter().position(|text| text == "狗").unwrap());
        assert!(!challenge.accepts(&bank, &extra));
        assert!(!challenge.accepts(&bank, &[selected[0]; 4]));
    }

    #[test]
    fn malformed_output_and_duplicate_distractors_are_rejected() {
        let mut malformed = challenge();
        malformed.draft.segments = vec!["训练".into(), "狗".into()];
        assert!(malformed.validate().is_err());
        let mut duplicate = challenge();
        duplicate.draft.distractors[0] = "训".into();
        assert!(duplicate.validate().is_err());
    }

    #[test]
    fn slots_limit_insertions_without_preventing_reorder_and_terminal_state_is_immutable() {
        let mut challenge = challenge();
        challenge.options.layout = PhraseLayout::Slots;
        challenge.options.granularity = PhraseGranularity::Words;
        challenge.readings = vec![None; 4];
        let bank = vec!["训练".into(), "模型".into(), "狗".into(), "人".into()];
        let mut state = PhraseState::default();
        state.move_tile(TileMove::Add(1), 4, Some(2));
        state.move_tile(TileMove::Before { tile: 0, target: 1 }, 4, Some(2));
        state.move_tile(TileMove::Add(2), 4, Some(2));
        assert_eq!(state.selected(), &[0, 1]);
        state.check(&challenge, &bank);
        assert_eq!(state.verdict(), Some(true));
        state.clear();
        assert_eq!(state.selected(), &[0, 1]);
    }

    #[test]
    fn mixed_groups_preserve_the_reference_and_slot_boundaries() {
        let mut challenge = challenge();
        challenge.options.granularity = PhraseGranularity::Mixed;
        challenge.options.layout = PhraseLayout::GroupedSlots;
        challenge.readings = vec![None; 5];
        assert!(challenge.validate().is_ok());
        assert_eq!(
            challenge.draft.answer_tiles(challenge.options),
            ["训练", "模", "型"]
        );
        assert_eq!(challenge.group_starts(), vec![1]);
        assert_eq!(challenge.answer_len(), 3);
        assert!(challenge.options.assisted());
    }

    #[test]
    fn hints_are_counted_once_and_do_not_modify_selection() {
        let mut challenge = challenge();
        let bank = vec![
            "训".into(),
            "练".into(),
            "模".into(),
            "型".into(),
            "狗".into(),
            "人".into(),
        ];
        let mut state = PhraseState::default();
        state.reveal_hint(&challenge, &bank);
        assert_eq!(state.hint().map(|hint| hint.text.as_str()), Some("训"));
        state.reveal_hint(&challenge, &bank);
        assert_eq!(state.hint_count(), 1);
        assert!(state.selected().is_empty());
        state.move_tile(TileMove::Add(0), bank.len(), None);
        assert!(state.hint().is_none());
        challenge.options.enable_hint = false;
        state.reveal_hint(&challenge, &bank);
        assert!(state.hint().is_none());
    }

    #[test]
    fn repeated_hanzi_require_distinct_occurrence_ids() {
        let mut challenge = challenge();
        challenge.target = "学习".into();
        challenge.draft.phrase = "学习学习".into();
        challenge.draft.segments = vec!["学习".into(), "学习".into()];
        assert!(challenge.validate().is_ok());
        let bank = vec![
            "学".into(),
            "习".into(),
            "学".into(),
            "习".into(),
            "狗".into(),
            "人".into(),
        ];
        assert!(challenge.accepts(&bank, &[0, 1, 2, 3]));
        assert!(!challenge.accepts(&bank, &[0, 1, 0, 1]));
    }
}
