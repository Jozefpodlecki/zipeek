use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::SentencePrompt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuilderChallengeError {
    InvalidContent,
    InvalidSegments,
    InvalidOrder,
    ReconstructionMismatch,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuilderChallenge {
    hanzi: String,
    meaning: String,
    pinyin: String,
    tiles: Vec<String>,
    accepted_orders: Vec<Vec<usize>>,
    explanation: String,
    bank_order: Vec<usize>,
}

impl BuilderChallenge {
    pub fn authored(prompt: &SentencePrompt, seed: u64) -> Result<Self, BuilderChallengeError> {
        let tiles = prompt.tiles.iter().map(|tile| (*tile).to_owned()).collect::<Vec<_>>();
        let accepted_orders = prompt.accepted_orders.iter().map(|order| order.to_vec()).collect::<Vec<_>>();
        let hanzi = accepted_orders.first().and_then(|order| reconstruct(&tiles, order))
            .ok_or(BuilderChallengeError::InvalidOrder)?;
        let challenge = Self {
            hanzi,
            meaning: prompt.meaning.to_owned(),
            pinyin: String::new(),
            bank_order: shuffled_indices(tiles.len(), seed),
            tiles,
            accepted_orders,
            explanation: prompt.explanation.to_owned(),
        };
        challenge.validate()?;
        Ok(challenge)
    }

    pub fn from_segments(
        hanzi: String,
        meaning: String,
        pinyin: String,
        segments: Vec<String>,
        explanation: String,
        seed: u64,
    ) -> Result<Self, BuilderChallengeError> {
        let len = segments.len();
        if !(2..=16).contains(&len) {
            return Err(BuilderChallengeError::InvalidSegments);
        }
        let mut challenge = Self {
            hanzi,
            meaning,
            pinyin,
            tiles: segments,
            accepted_orders: vec![(0..len).collect()],
            explanation,
            bank_order: shuffled_indices(len, seed),
        };
        challenge.validate()?;
        if challenge.grade(&challenge.bank_order) {
            let mut changed = false;
            'outer: for left in 0..len {
                for right in left + 1..len {
                    challenge.bank_order.swap(left, right);
                    if !challenge.grade(&challenge.bank_order) {
                        changed = true;
                        break 'outer;
                    }
                    challenge.bank_order.swap(left, right);
                }
            }
            if !changed {
                return Err(BuilderChallengeError::InvalidSegments);
            }
        }
        challenge.validate_prepared()?;
        Ok(challenge)
    }

    pub fn validate_prepared(&self) -> Result<(), BuilderChallengeError> {
        self.validate()?;
        if self.accepted_orders.len() != 1
            || !self.accepted_orders[0].iter().copied().eq(0..self.tiles.len())
            || self.grade(&self.bank_order)
        {
            return Err(BuilderChallengeError::InvalidOrder);
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<(), BuilderChallengeError> {
        if !valid_text(&self.hanzi, 140) || !valid_text(&self.meaning, 280)
            || !valid_text(&self.explanation, 600) || self.pinyin.chars().count() > 2000
            || self.pinyin.chars().any(char::is_control) || self.pinyin.trim() != self.pinyin
        {
            return Err(BuilderChallengeError::InvalidContent);
        }
        if !(2..=16).contains(&self.tiles.len())
            || self.tiles.iter().any(|tile| !valid_text(tile, 80))
            || self.tiles.iter().collect::<BTreeSet<_>>().len() < 2
        {
            return Err(BuilderChallengeError::InvalidSegments);
        }
        if self.accepted_orders.is_empty() || self.accepted_orders.len() > 16
            || self.accepted_orders.iter().collect::<BTreeSet<_>>().len() != self.accepted_orders.len()
            || self.accepted_orders.iter().any(|order| reconstruct(&self.tiles, order).is_none())
            || reconstruct(&self.tiles, &self.bank_order).is_none()
        {
            return Err(BuilderChallengeError::InvalidOrder);
        }
        if reconstruct(&self.tiles, &self.accepted_orders[0]).as_deref() != Some(self.hanzi.as_str()) {
            return Err(BuilderChallengeError::ReconstructionMismatch);
        }
        Ok(())
    }

    pub fn hanzi(&self) -> &str { &self.hanzi }
    pub fn meaning(&self) -> &str { &self.meaning }
    pub fn pinyin(&self) -> &str { &self.pinyin }
    pub fn tiles(&self) -> &[String] { &self.tiles }
    pub fn explanation(&self) -> &str { &self.explanation }
    pub fn bank_order(&self) -> &[usize] { &self.bank_order }

    pub fn sentence(&self, order: &[usize]) -> Option<String> {
        self.validate().ok()?;
        reconstruct(&self.tiles, order)
    }

    pub fn grade(&self, order: &[usize]) -> bool {
        let Some(answer) = self.sentence(order) else { return false; };
        self.accepted_orders.iter().any(|accepted| {
            reconstruct(&self.tiles, accepted).is_some_and(|text| text == answer)
        })
    }
}

fn valid_text(value: &str, max: usize) -> bool {
    !value.is_empty() && value.trim() == value && value.chars().count() <= max
        && !value.chars().any(char::is_control)
}

fn reconstruct(tiles: &[String], order: &[usize]) -> Option<String> {
    if order.len() != tiles.len() { return None; }
    let mut used = vec![false; tiles.len()];
    let mut text = String::new();
    for &id in order {
        let tile = tiles.get(id)?;
        if used[id] { return None; }
        used[id] = true;
        text.push_str(tile);
    }
    Some(text)
}

pub(super) fn shuffled_indices(len: usize, seed: u64) -> Vec<usize> {
    let mut indices: Vec<_> = (0..len).collect();
    let mut state = seed ^ 0x9e3779b97f4a7c15;
    for i in (1..indices.len()).rev() {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let j = (state.wrapping_mul(0x2545f4914f6cdd1d) % (i as u64 + 1)) as usize;
        indices.swap(i, j);
    }
    indices
}

#[cfg(test)]
mod tests {
    use super::{BuilderChallenge, BuilderChallengeError};

    fn challenge() -> BuilderChallenge {
        BuilderChallenge::from_segments(
            "我和我".into(), "Me and me".into(), "wo he wo".into(),
            ["我", "和", "我"].map(str::to_owned).to_vec(), "Example".into(), 12,
        ).unwrap()
    }

    #[test]
    fn interchangeable_visible_tiles_are_graded_by_reconstruction() {
        let prepared = challenge();
        assert!(prepared.grade(&[0, 1, 2]));
        assert!(prepared.grade(&[2, 1, 0]));
        assert!(!prepared.grade(&[0, 1, 0]));
        assert!(!prepared.grade(&[0, 2, 1]));
        assert!(!prepared.grade(prepared.bank_order()));
    }

    #[test]
    fn authoritative_sentence_must_match_segments() {
        assert_eq!(BuilderChallenge::from_segments(
            "我去学校".into(), "I go to school".into(), String::new(),
            vec!["我".into(), "学校".into()], "Example".into(), 12,
        ), Err(BuilderChallengeError::ReconstructionMismatch));
    }
}
