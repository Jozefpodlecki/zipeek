//! Learner-selectable policy for basic handwriting forms. This is deliberately
//! an explicit list, not a stroke-count heuristic.
use serde::{Deserialize, Serialize};

pub mod assessment;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WritingCharacterPolicy {
    #[default]
    SkipTrivial,
    IncludeAll,
}

impl WritingCharacterPolicy {
    pub fn allows(self, character: char) -> bool {
        self == Self::IncludeAll
            || !matches!(
                character,
                '一' | '二'
                    | '三'
                    | '十'
                    | '八'
                    | '人'
                    | '入'
                    | '了'
                    | '又'
                    | '刀'
                    | '力'
                    | '卜'
                    | '上'
                    | '下'
                    | '心'
                    | '不'
                    | '大'
                    | '小'
                    | '口'
                    | '工'
                    | '土'
                    | '士'
                    | '干'
                    | '千'
                    | '丁'
                    | '七'
                    | '九'
                    | '山'
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_serialization_is_stable() {
        assert_eq!(
            serde_json::to_string(&WritingCharacterPolicy::SkipTrivial).unwrap(),
            "\"skip_trivial\""
        );
        assert_eq!(
            serde_json::from_str::<WritingCharacterPolicy>("\"include_all\"").unwrap(),
            WritingCharacterPolicy::IncludeAll
        );
    }

    #[test]
    fn basic_forms_are_optional_not_all_low_stroke_characters() {
        for character in "一二三十八人入了又刀力卜上下心不大小口工土士干千丁七九山".chars()
        {
            assert!(!WritingCharacterPolicy::default().allows(character));
            assert!(WritingCharacterPolicy::IncludeAll.allows(character));
        }
        for character in "之女水火永".chars() {
            assert!(WritingCharacterPolicy::default().allows(character));
        }
    }
}

/// The prefix is supplied by the challenge, never credited as learner ink.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WritingMode {
    #[default]
    Full,
    Remaining,
    Mixed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrefillAmount {
    Quarter,
    #[default]
    Half,
    ThreeQuarters,
    Random,
}

impl WritingMode {
    pub fn prefix(self, amount: PrefillAmount, total: usize, seed: u64) -> usize {
        if total < 2 || self == Self::Full || (self == Self::Mixed && seed & 1 == 0) {
            return 0;
        }
        let count = match amount {
            PrefillAmount::Quarter => total / 4,
            PrefillAmount::Half => total / 2,
            PrefillAmount::ThreeQuarters => total.saturating_mul(3) / 4,
            PrefillAmount::Random => 1 + ((seed >> 1) % (total - 1) as u64) as usize,
        };
        count.clamp(1, total - 1)
    }
}

#[cfg(test)]
mod prefill_tests {
    use super::*;
    #[test]
    fn deterministic_and_never_completes_the_challenge() {
        assert_eq!(WritingMode::Remaining.prefix(PrefillAmount::Half, 10, 0), 5);
        assert_eq!(WritingMode::Mixed.prefix(PrefillAmount::Half, 10, 0), 0);
        assert_eq!(WritingMode::Mixed.prefix(PrefillAmount::Half, 10, 1), 5);
        for total in 0..64 {
            for seed in [0, 1, 42, u64::MAX] {
                for amount in [
                    PrefillAmount::Quarter,
                    PrefillAmount::Half,
                    PrefillAmount::ThreeQuarters,
                    PrefillAmount::Random,
                ] {
                    let count = WritingMode::Remaining.prefix(amount, total, seed);
                    assert!(count <= total.saturating_sub(1));
                    assert_eq!(count, WritingMode::Remaining.prefix(amount, total, seed));
                }
            }
        }
    }
}
