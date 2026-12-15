use serde::{Deserialize, Serialize};
use zipeek_core::{practice::QuizModality, seeded_random::SeededRandom};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChoiceCounts(u8);

impl ChoiceCounts {
    pub const MIN: u8 = 2;
    pub const MAX: u8 = 6;
    const MASK: u8 = 0b0111_1100;

    pub fn from_values(values: impl IntoIterator<Item = u8>) -> Option<Self> {
        let mut mask = 0;
        for count in values {
            if !(Self::MIN..=Self::MAX).contains(&count) || mask & (1 << count) != 0 {
                return None;
            }
            mask |= 1 << count;
        }
        let counts = Self(mask);
        counts.valid().then_some(counts)
    }

    pub const fn contains(self, count: u8) -> bool {
        count >= Self::MIN && count <= Self::MAX && self.0 & (1 << count) != 0
    }

    pub const fn valid(self) -> bool {
        self.0 != 0 && self.0 & !Self::MASK == 0
    }

    pub fn values(self) -> impl Iterator<Item = u8> {
        (Self::MIN..=Self::MAX).filter(move |count| self.contains(*count))
    }

    pub fn toggled(self, count: u8) -> Self {
        if !(Self::MIN..=Self::MAX).contains(&count) {
            return self;
        }
        let next = Self(self.0 ^ (1 << count));
        if next.valid() { next } else { self }
    }

    pub fn choose(self, seed: u64) -> Option<usize> {
        if !self.valid() {
            return None;
        }
        let mut values: Vec<_> = self.values().collect();
        let mut rng = SeededRandom::new(seed ^ 0x4e17_b6d3_891c_2a05);
        rng.shuffle(&mut values);
        values.first().map(|count| usize::from(*count))
    }
}

impl Default for ChoiceCounts {
    fn default() -> Self {
        Self(1 << 4)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectionCounts {
    pub text: ChoiceCounts,
    pub image: ChoiceCounts,
    pub audio: ChoiceCounts,
}

impl Default for SelectionCounts {
    fn default() -> Self {
        Self {
            text: ChoiceCounts::default(),
            image: ChoiceCounts((1 << 2) | (1 << 3)),
            audio: ChoiceCounts((1 << 2) | (1 << 3)),
        }
    }
}

impl SelectionCounts {
    pub const fn valid(self) -> bool {
        self.text.valid() && self.image.valid() && self.audio.valid()
    }

    pub const fn for_answer(self, modality: QuizModality) -> ChoiceCounts {
        match modality {
            QuizModality::Audio => self.audio,
            QuizModality::Image => self.image,
            _ => self.text,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_are_nonempty_bounded_and_reproducible() {
        let initial = ChoiceCounts::default();
        assert_eq!(initial.toggled(4), initial);
        assert_eq!(initial.toggled(7), initial);
        let counts = initial.toggled(2).toggled(3).toggled(4);
        assert_eq!(counts.values().collect::<Vec<_>>(), vec![2, 3]);
        for seed in 0..100 {
            assert_eq!(counts.choose(seed), counts.choose(seed));
            assert!(matches!(counts.choose(seed), Some(2 | 3)));
        }
        assert!(ChoiceCounts(128).choose(0).is_none());
        assert!(ChoiceCounts(0).choose(0).is_none());
    }
}
