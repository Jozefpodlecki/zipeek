mod compatibility;
mod generation;

pub use generation::supports;
use generation::{choose_review_words, choose_words, shuffle};

use std::collections::BTreeMap;
use zipeek_core::{HskLevel, Word, normalize_for_comparison};

use super::catalogue::{IconWord, all_words};
use super::config::{Assistance, GameConfig, MistakeLimit, Source};

#[derive(Clone, PartialEq)]
pub struct Candidate {
    pub association: IconWord,
    pub reading: String,
    pub dictionary: Option<Word>,
}

pub fn candidates(dictionary: &[Word], source: Source) -> Vec<Candidate> {
    let mut attested = BTreeMap::<&str, Vec<&Word>>::new();
    for word in dictionary {
        let eligible = match source {
            Source::Curated => true,
            Source::Hsk(HskLevel::Hsk2(level)) => word.hsk2_level == Some(level),
            Source::Hsk(HskLevel::Hsk3(level)) => word.hsk3_level == Some(level),
        };
        if eligible && !word.pinyin.trim().is_empty() {
            attested
                .entry(word.simplified.as_str())
                .or_default()
                .push(word);
        }
    }
    all_words()
        .into_iter()
        .filter_map(|association| {
            let expected = normalize_for_comparison(association.pinyin);
            let resolved = attested.get(association.hanzi).and_then(|entries| {
                entries
                    .iter()
                    .copied()
                    .filter(|word| {
                        normalize_for_comparison(
                            word.pinyin_numeric.as_deref().unwrap_or(&word.pinyin),
                        ) == expected
                    })
                    .min_by_key(|word| word.id)
            });
            let reading = match (source, resolved) {
                (_, Some(word)) => word.pinyin.clone(),
                (Source::Curated, None) => association.pinyin.to_owned(),
                (Source::Hsk(_), None) => return None,
            };
            Some(Candidate {
                association,
                reading,
                dictionary: resolved.cloned(),
            })
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub word_index: usize,
    pub icon: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    Idle,
    Selected(Tile),
    Incorrect {
        first: Tile,
        second: Tile,
        revision: u64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Matched,
    Assisted,
    Failed,
}

impl Outcome {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Matched => "Matched",
            Self::Assisted => "Assisted",
            Self::Failed => "Failed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PairStatus {
    Available,
    Hinted,
    Resolved { outcome: Outcome, order: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PairState {
    mistakes: usize,
    status: PairStatus,
}

#[derive(Clone, PartialEq)]
pub struct HistoryEntry {
    pub candidate: Candidate,
    pub outcome: Outcome,
    pub mistakes: usize,
}

#[derive(Clone, PartialEq)]
pub struct Round {
    pairs: Vec<PairState>,
    mistake_limit: MistakeLimit,
    assistance: Assistance,
    reveal_failed: bool,
    words: Vec<Candidate>,
    tiles: Vec<Tile>,
    selection: Selection,
    attempts: usize,
    revision: u64,
    inspected: Option<usize>,
}

impl Round {
    pub fn new(pool: &[Candidate], count: usize, seed: u64, config: GameConfig) -> Option<Self> {
        if count == 0 {
            return None;
        }
        let words = choose_words(pool, count, seed).or_else(|| choose_words(pool, count, 17))?;
        Some(Self::from_words(words, seed, config))
    }

    fn from_words(words: Vec<Candidate>, seed: u64, config: GameConfig) -> Self {
        let mut tiles: Vec<_> = (0..words.len())
            .flat_map(|word_index| {
                [
                    Tile {
                        word_index,
                        icon: true,
                    },
                    Tile {
                        word_index,
                        icon: false,
                    },
                ]
            })
            .collect();
        shuffle(&mut tiles, seed.wrapping_add(0x9e37_79b9_7f4a_7c15));
        Self {
            pairs: vec![
                PairState {
                    mistakes: 0,
                    status: PairStatus::Available,
                };
                words.len()
            ],
            mistake_limit: config.mistake_limit,
            assistance: config.assistance,
            reveal_failed: config.reveal_failed,
            words,
            tiles,
            selection: Selection::Idle,
            attempts: 0,
            revision: 0,
            inspected: None,
        }
    }

    fn requires_review(&self, index: usize, config: GameConfig) -> bool {
        match self.outcome(index) {
            Some(Outcome::Failed) => config.review_failed,
            Some(Outcome::Assisted) => config.review_assisted,
            _ => false,
        }
    }

    pub fn can_review(&self, config: GameConfig) -> bool {
        self.complete() && (0..self.words.len()).any(|index| self.requires_review(index, config))
    }

    pub fn review(&self, pool: &[Candidate], seed: u64, config: GameConfig) -> Option<Self> {
        if !self.can_review(config) {
            return None;
        }
        let targets = self
            .words
            .iter()
            .enumerate()
            .filter(|(index, _)| self.requires_review(*index, config))
            .map(|(_, candidate)| candidate.clone())
            .collect::<Vec<_>>();
        let count = [4, 6, 8, 12]
            .into_iter()
            .find(|&count| count >= targets.len())?;
        let words = choose_review_words(&targets, pool, &self.words, count, seed)?;
        Some(Self::from_words(words, seed, config))
    }

    pub fn failed(&self, index: usize) -> bool {
        self.outcome(index) == Some(Outcome::Failed)
    }

    pub fn hinted(&self, index: usize) -> bool {
        matches!(self.pairs[index].status, PairStatus::Hinted)
    }

    pub fn resolved(&self, index: usize) -> bool {
        self.outcome(index).is_some()
    }

    fn outcome(&self, index: usize) -> Option<Outcome> {
        match self.pairs[index].status {
            PairStatus::Resolved { outcome, .. } => Some(outcome),
            _ => None,
        }
    }

    fn resolved_pairs(&self) -> Vec<(usize, Outcome)> {
        let mut resolved: Vec<_> = self
            .pairs
            .iter()
            .enumerate()
            .filter_map(|(index, pair)| match pair.status {
                PairStatus::Resolved { outcome, order } => Some((order, index, outcome)),
                _ => None,
            })
            .collect();
        resolved.sort_unstable_by_key(|(order, _, _)| *order);
        resolved
            .into_iter()
            .map(|(_, index, outcome)| (index, outcome))
            .collect()
    }

    pub fn outcomes(&self) -> Vec<Outcome> {
        self.resolved_pairs()
            .into_iter()
            .map(|(_, outcome)| outcome)
            .collect()
    }

    pub fn history(&self) -> Vec<HistoryEntry> {
        self.resolved_pairs()
            .into_iter()
            .map(|(index, outcome)| HistoryEntry {
                candidate: self.words[index].clone(),
                outcome,
                mistakes: self.pairs[index].mistakes,
            })
            .collect()
    }

    fn resolve(&mut self, index: usize, outcome: Outcome) {
        let order = self
            .pairs
            .iter()
            .filter(|pair| matches!(pair.status, PairStatus::Resolved { .. }))
            .count();
        self.pairs[index].status = PairStatus::Resolved { outcome, order };
        self.inspected = if outcome == Outcome::Failed && !self.reveal_failed {
            None
        } else {
            Some(index)
        };
    }

    pub fn words(&self) -> &[Candidate] {
        &self.words
    }
    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }
    pub fn selection(&self) -> Selection {
        self.selection
    }
    pub fn matched(&self, index: usize) -> bool {
        matches!(
            self.outcome(index),
            Some(Outcome::Matched | Outcome::Assisted)
        )
    }
    pub fn matched_count(&self) -> usize {
        (0..self.pairs.len())
            .filter(|&index| self.matched(index))
            .count()
    }
    pub fn attempts(&self) -> usize {
        self.attempts
    }
    pub fn inspected(&self) -> Option<&Candidate> {
        self.inspected.and_then(|index| self.words.get(index))
    }
    pub fn complete(&self) -> bool {
        (0..self.pairs.len()).all(|index| self.resolved(index))
    }

    pub fn choose(&mut self, tile: Tile) {
        if tile.word_index >= self.words.len() {
            return;
        }
        if self.resolved(tile.word_index) {
            self.inspected = Some(tile.word_index);
            return;
        }
        self.revision = self.revision.wrapping_add(1);
        self.selection = match self.selection {
            Selection::Selected(first) if first == tile => Selection::Idle,
            Selection::Selected(first) if first.icon != tile.icon => {
                self.attempts += 1;
                if first.word_index == tile.word_index {
                    let outcome = if self.hinted(tile.word_index) {
                        Outcome::Assisted
                    } else {
                        Outcome::Matched
                    };
                    self.resolve(tile.word_index, outcome);
                    Selection::Idle
                } else {
                    let index = first.word_index;
                    self.pairs[index].mistakes += 1;
                    if self
                        .mistake_limit
                        .count()
                        .is_some_and(|limit| self.pairs[index].mistakes >= limit)
                    {
                        let should_fail = match self.assistance {
                            Assistance::Fail => true,
                            Assistance::HintThenFail => self.hinted(index),
                            Assistance::Hint => false,
                        };
                        if should_fail {
                            self.resolve(index, Outcome::Failed);
                            self.selection = Selection::Idle;
                            return;
                        }
                        self.pairs[index].status = PairStatus::Hinted;
                    }
                    Selection::Incorrect {
                        first,
                        second: tile,
                        revision: self.revision,
                    }
                }
            }
            _ => Selection::Selected(tile),
        };
    }

    pub fn clear_incorrect(&mut self, revision: u64) {
        if matches!(self.selection, Selection::Incorrect { revision: current, .. } if current == revision)
        {
            self.selection = Selection::Idle;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::compatibility::{compatible, similar_icons};
    use super::*;

    #[test]
    fn assistance_resolves_only_the_prompt_pair() {
        let mut board = Round::new(&pool(), 4, 17, GameConfig::default()).unwrap();
        let prompt = Tile {
            word_index: 0,
            icon: true,
        };
        let wrong = Tile {
            word_index: 1,
            icon: false,
        };
        for _ in 0..2 {
            board.choose(prompt);
            board.choose(wrong);
        }
        assert!(board.hinted(0));
        assert!(!board.failed(0));
        board.choose(prompt);
        board.choose(wrong);
        assert!(board.failed(0));
        assert!(!board.resolved(1));
        assert_eq!(board.outcomes(), vec![Outcome::Failed]);
        board.choose(prompt);
        assert_eq!(board.attempts(), 3);
    }

    #[test]
    fn assistance_policies_preserve_typed_outcomes() {
        for (assistance, limit, expected) in [
            (Assistance::Hint, MistakeLimit::Two, Outcome::Assisted),
            (Assistance::Fail, MistakeLimit::Two, Outcome::Failed),
            (Assistance::HintThenFail, MistakeLimit::Two, Outcome::Failed),
            (Assistance::Fail, MistakeLimit::Unlimited, Outcome::Matched),
        ] {
            let mut board = Round::new(
                &pool(),
                4,
                17,
                GameConfig {
                    assistance,
                    mistake_limit: limit,
                    ..GameConfig::default()
                },
            )
            .unwrap();
            let prompt = Tile {
                word_index: 0,
                icon: true,
            };
            let wrong = Tile {
                word_index: 1,
                icon: false,
            };
            for _ in 0..3 {
                if !board.resolved(0) {
                    board.choose(prompt);
                    board.choose(wrong);
                }
            }
            if !board.resolved(0) {
                board.choose(prompt);
                board.choose(Tile {
                    word_index: 0,
                    icon: false,
                });
            }
            assert_eq!(board.outcomes(), vec![expected]);
            assert_eq!(board.history()[0].outcome, expected);
            assert_eq!(
                board.history()[0].mistakes,
                if assistance == Assistance::Fail && limit != MistakeLimit::Unlimited {
                    2
                } else {
                    3
                }
            );
            assert_eq!(
                board.matched_count(),
                if expected == Outcome::Failed { 0 } else { 1 }
            );
            assert!(!board.resolved(1));
            let attempts = board.attempts();
            board.choose(prompt);
            assert_eq!(board.attempts(), attempts);
            for index in 1..4 {
                for icon in [true, false] {
                    board.choose(Tile {
                        word_index: index,
                        icon,
                    });
                }
            }
            assert!(board.complete());
            assert_eq!(board.outcomes().len(), 4);
            assert_eq!(board.history()[0].outcome, expected);
        }
    }

    fn pool() -> Vec<Candidate> {
        all_words()
            .into_iter()
            .map(|association| Candidate {
                association,
                reading: String::new(),
                dictionary: None,
            })
            .collect()
    }

    #[test]
    fn general_mapping_pass_02_supports_compatible_rounds() {
        let spellings = [
            "泡温泉",
            "肖像",
            "试管",
            "长方形",
            "浴盆",
            "身份证",
            "药瓶",
            "正方形",
            "拍手",
            "坐便器",
            "小麦",
            "轮渡",
            "大虾",
            "台阶",
            "玻璃杯",
            "露珠",
            "药丸",
            "猫咪",
            "磁石",
            "电筒",
            "客机",
            "书本",
            "落日",
            "犬",
        ];
        let restricted: Vec<_> = pool()
            .into_iter()
            .filter(|candidate| spellings.contains(&candidate.association.hanzi))
            .collect();
        for count in [4, 6, 8, 12] {
            for seed in 1..20 {
                let selected = choose_words(&restricted, count, seed).unwrap();
                assert_eq!(selected.len(), count);
                for (index, candidate) in selected.iter().enumerate() {
                    assert!(super::super::catalogue::associated(
                        candidate.association.icon_key,
                        candidate.association.hanzi,
                    ));
                    assert!(
                        selected
                            .iter()
                            .enumerate()
                            .all(|(other, word)| { index == other || compatible(candidate, word) })
                    );
                }
            }
        }
    }

    #[test]
    fn general_mapping_pass_03_supports_compatible_rounds() {
        let spellings = [
            "边框",
            "接口",
            "水烟壶",
            "止咳",
            "办公楼",
            "音响设备",
            "浏览器",
            "镜像",
            "犬只",
            "鼓点",
            "音频",
            "签署",
            "裁决",
            "病患",
            "证件",
            "救急",
            "消音",
            "校舍",
            "匙",
            "凋谢",
            "牙",
            "魔术棒",
            "货仓",
            "太极图",
            "对齐",
            "双向",
            "床铺",
            "入睡",
            "阅览",
            "楼宇",
            "年月",
            "车子",
            "钟表",
            "淋雨",
            "飘雪",
            "听觉",
            "耳",
            "文本",
            "保密",
            "全世界",
            "井号",
            "爱心",
            "叶",
            "无语",
            "减号",
            "乐音",
            "呼出",
            "手机",
            "铁路线",
            "检修",
        ];
        let restricted: Vec<_> = pool()
            .into_iter()
            .filter(|candidate| spellings.contains(&candidate.association.hanzi))
            .collect();
        for count in [4, 6, 8, 12] {
            for seed in 1..20 {
                let selected = choose_words(&restricted, count, seed).unwrap();
                assert_eq!(selected.len(), count);
                for (index, candidate) in selected.iter().enumerate() {
                    assert!(super::super::catalogue::associated(
                        candidate.association.icon_key,
                        candidate.association.hanzi,
                    ));
                    assert!(
                        selected
                            .iter()
                            .enumerate()
                            .all(|(other, word)| { index == other || compatible(candidate, word) })
                    );
                }
            }
        }
    }

    #[test]
    fn general_mapping_pass_04_supports_compatible_rounds() {
        let spellings = [
            "电传",
            "病毒学",
            "绘图",
            "下锚",
            "座椅",
            "读书人",
            "快照",
            "迷雾",
            "雨势",
            "裁切",
            "王权",
            "软饮料",
            "色子",
            "赠礼",
            "无穷大",
            "月色",
            "百分号",
            "刻度",
            "阳光",
            "体温",
            "载货",
            "打伞",
            "劲风",
            "扳钳",
        ];
        let restricted: Vec<_> = pool()
            .into_iter()
            .filter(|candidate| spellings.contains(&candidate.association.hanzi))
            .collect();
        for count in [4, 6, 8, 12] {
            for seed in 1..20 {
                let selected = choose_words(&restricted, count, seed).unwrap();
                assert_eq!(selected.len(), count);
                for (index, candidate) in selected.iter().enumerate() {
                    assert!(super::super::catalogue::associated(
                        candidate.association.icon_key,
                        candidate.association.hanzi,
                    ));
                    assert!(
                        selected
                            .iter()
                            .enumerate()
                            .all(|(other, word)| { index == other || compatible(candidate, word) })
                    );
                }
            }
        }
    }

    #[test]
    fn boards_have_no_catalogued_cross_matches() {
        for seed in 1..20 {
            let board = Round::new(
                &pool(),
                12,
                seed,
                GameConfig {
                    mistake_limit: MistakeLimit::Unlimited,
                    ..GameConfig::default()
                },
            )
            .unwrap();
            for (index, word) in board.words().iter().enumerate() {
                assert!(
                    board
                        .words()
                        .iter()
                        .enumerate()
                        .all(|(other, candidate)| index == other || compatible(word, candidate))
                );
            }
        }
    }

    #[test]
    fn inspection_requires_a_match_and_does_not_change_score() {
        let mut board = Round::new(
            &pool(),
            4,
            17,
            GameConfig {
                mistake_limit: MistakeLimit::Unlimited,
                ..GameConfig::default()
            },
        )
        .unwrap();
        let icon = Tile {
            word_index: 0,
            icon: true,
        };
        let hanzi = Tile {
            word_index: 0,
            icon: false,
        };
        board.choose(icon);
        assert!(board.inspected().is_none());
        board.choose(hanzi);
        assert_eq!(
            board.inspected().unwrap().association.hanzi,
            board.words()[0].association.hanzi
        );
        board.choose(Tile {
            word_index: 1,
            icon: true,
        });
        let selection = board.selection();
        board.choose(hanzi);
        assert_eq!(board.selection(), selection);
        assert_eq!(board.attempts(), 1);
        assert_eq!(board.matched_count(), 1);
    }

    #[test]
    fn same_kind_reselects_and_stale_feedback_cannot_clear_new_feedback() {
        let mut board = Round::new(
            &pool(),
            6,
            17,
            GameConfig {
                mistake_limit: MistakeLimit::Unlimited,
                ..GameConfig::default()
            },
        )
        .unwrap();
        let first = Tile {
            word_index: 0,
            icon: true,
        };
        let second = Tile {
            word_index: 1,
            icon: true,
        };
        let wrong = Tile {
            word_index: 0,
            icon: false,
        };
        board.choose(first);
        board.choose(second);
        assert_eq!(board.selection(), Selection::Selected(second));
        assert_eq!(board.attempts(), 0);
        board.choose(wrong);
        let Selection::Incorrect { revision, .. } = board.selection() else {
            panic!("expected mismatch")
        };
        board.choose(second);
        board.choose(wrong);
        board.clear_incorrect(revision);
        assert!(matches!(board.selection(), Selection::Incorrect { .. }));
        assert_eq!(board.attempts(), 2);
    }
    #[test]
    fn expanded_catalogue_excludes_known_visual_ambiguity() {
        assert!(similar_icons("lucide:sunrise", "lucide:sunset"));
        assert!(similar_icons(
            "font-awesome-solid:faucet",
            "font-awesome-solid:faucet-drip"
        ));
        assert!(similar_icons("bootstrap:intersect", "bootstrap:union"));
        assert!(similar_icons(
            "font-awesome-solid:earth-africa",
            "font-awesome-solid:earth-oceania"
        ));
        assert!(!similar_icons(
            "bootstrap:ladder",
            "font-awesome-solid:user-doctor"
        ));
        assert!(similar_icons(
            "lipis-flag-icons-4-x-3:au",
            "lipis-flag-icons-4-x-3:nz"
        ));
        assert!(similar_icons("lucide:lock", "lucide:unlock"));
        assert!(!similar_icons("lucide:swords", "font-awesome-solid:tooth"));
    }

    #[test]
    fn reviewed_pictograms_cannot_share_a_board_with_visual_alternatives() {
        let pool = pool();
        for (left, right) in [
            ("lucide:mountain", "lucide:mountain-snow"),
            ("font-awesome-solid:umbrella-beach", "lucide:umbrella"),
            ("font-awesome-solid:id-card", "bootstrap:person-vcard"),
            ("lucide:zap-off", "lucide:zap"),
            ("lucide:arrow-up-left", "lucide:arrow-up-right"),
            ("octicons:apps-16", "lucide:grid"),
            ("octicons:apps-16", "bootstrap:grid-3x3"),
            ("lucide:baseline", "font-awesome-solid:underline"),
            ("lipis-flag-icons-4-x-3:ad", "lipis-flag-icons-4-x-3:ro"),
            ("lipis-flag-icons-4-x-3:ae", "lipis-flag-icons-4-x-3:jo"),
            ("lipis-flag-icons-4-x-3:bh", "lipis-flag-icons-4-x-3:qa"),
            ("lipis-flag-icons-4-x-3:bf", "lipis-flag-icons-4-x-3:gh"),
            ("lipis-flag-icons-4-x-3:az", "lipis-flag-icons-4-x-3:uz"),
            ("lucide:bed-single", "lucide:bed-double"),
            ("lucide:bed-single", "lucide:bed"),
            ("lucide:cross", "lucide:plus"),
            ("font-awesome-solid:0", "lucide:circle"),
            ("font-awesome-solid:6", "font-awesome-solid:9"),
            ("font-awesome-solid:bars", "lucide:list"),
            ("font-awesome-solid:box-tissue", "lucide:box"),
            ("font-awesome-solid:book-medical", "lucide:book-open"),
            (
                "font-awesome-solid:child-reaching",
                "font-awesome-solid:child",
            ),
            ("font-awesome-solid:business-time", "lucide:briefcase"),
            (
                "font-awesome-solid:arrow-up-from-water-pump",
                "font-awesome-solid:faucet",
            ),
            (
                "font-awesome-solid:check-to-slot",
                "font-awesome-solid:person-booth",
            ),
        ] {
            let left = pool
                .iter()
                .find(|word| word.association.icon_key == left)
                .unwrap()
                .clone();
            let right = pool
                .iter()
                .find(|word| word.association.icon_key == right)
                .unwrap()
                .clone();
            assert!(!compatible(&left, &right));
            assert!(!compatible(&right, &left));
            assert!(
                Round::new(
                    &[left, right],
                    2,
                    17,
                    GameConfig {
                        mistake_limit: MistakeLimit::Unlimited,
                        ..GameConfig::default()
                    }
                )
                .is_none()
            );
        }
    }

    #[test]
    fn new_objects_and_polysemous_words_cannot_cross_match() {
        let candidates = pool();
        for (left, right) in [
            ("lucide:heart", "lucide:target"),
            ("font-awesome-solid:cookie-bite", "lucide:utensils"),
            ("font-awesome-solid:cookie-bite", "lucide:apple"),
            ("font-awesome-solid:cookie-bite", "lucide:banana"),
            ("font-awesome-solid:cookie-bite", "lucide:cherry"),
            ("font-awesome-solid:cookie-bite", "lucide:grape"),
            ("font-awesome-solid:cookie-bite", "lucide:citrus"),
            ("font-awesome-solid:cookie-bite", "lucide:carrot"),
            ("font-awesome-solid:cookie-bite", "lucide:egg"),
            ("font-awesome-solid:cookie-bite", "lucide:drumstick"),
            ("font-awesome-solid:cookie-bite", "lucide:croissant"),
            ("font-awesome-solid:cookie-bite", "lucide:cake"),
            ("font-awesome-solid:cookie-bite", "lucide:ice-cream"),
            ("font-awesome-solid:cookie-bite", "lucide:pizza"),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:cheese",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:hotdog",
            ),
            ("font-awesome-solid:cookie-bite", "lucide:chef-hat"),
            ("font-awesome-solid:cookie-bite", "font-awesome-solid:spoon"),
            ("font-awesome-solid:cookie-bite", "lucide:microwave"),
            ("font-awesome-solid:cookie-bite", "lucide:refrigerator"),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:fire-burner",
            ),
            ("font-awesome-solid:cookie-bite", "font-awesome-solid:sink"),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:bread-slice",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:pepper-hot",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:bowl-rice",
            ),
            ("font-awesome-solid:cookie-bite", "font-awesome-solid:jar"),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:blender",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:kitchen-set",
            ),
            ("font-awesome-solid:cookie-bite", "font-awesome-solid:bacon"),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:burger",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:bottle-water",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:plate-wheat",
            ),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:jar-wheat",
            ),
            ("font-awesome-solid:cookie-bite", "lucide:egg-fried"),
            (
                "font-awesome-solid:cookie-bite",
                "font-awesome-solid:bowl-food",
            ),
            ("font-awesome-solid:cookie-bite", "lucide:bone"),
            ("font-awesome-solid:cookie-bite", "lucide:cog"),
            ("bootstrap:bricks", "font-awesome-solid:trowel-bricks"),
            ("bootstrap:ev-front", "lucide:car"),
            ("bootstrap:ev-front", "font-awesome-solid:train-tram"),
            ("bootstrap:earbuds", "lucide:headphones"),
            ("bootstrap:nut", "lucide:hexagon"),
            ("bootstrap:cone-striped", "bootstrap:cone"),
            ("bootstrap:gender-female", "bootstrap:gender-male"),
            ("bootstrap:soundwave", "lucide:activity"),
            ("bootstrap:suit-club", "lucide:clover"),
            ("bootstrap:suit-spade", "lucide:heart"),
            ("lucide:diamond", "lucide:square"),
            ("bootstrap:router", "bootstrap:modem"),
            ("bootstrap:music-player", "lucide:radio"),
            ("bootstrap:wrench-adjustable", "lucide:wrench"),
            ("bootstrap:paint-bucket", "lucide:brush"),
            ("bootstrap:easel-3", "font-awesome-solid:chalkboard"),
            ("bootstrap:truck-flatbed", "lucide:truck"),
            ("font-awesome-solid:cookie-bite", "lucide:cookie"),
            ("font-awesome-solid:democrat", "font-awesome-solid:horse"),
            ("font-awesome-solid:gopuram", "font-awesome-solid:vihara"),
            (
                "font-awesome-solid:greater-than-equal",
                "font-awesome-solid:greater-than",
            ),
            ("font-awesome-solid:face-smile", "lucide:music"),
            ("lucide:thermometer-sun", "lucide:flame"),
            (
                "font-awesome-solid:handshake-angle",
                "lucide:heart-handshake",
            ),
            ("bootstrap:tools", "lucide:hammer"),
            ("bootstrap:tools", "lucide:wrench"),
            ("bootstrap:tools", "lucide:axe"),
            ("bootstrap:tools", "lucide:scissors"),
            ("bootstrap:tools", "lucide:shovel"),
            ("bootstrap:tools", "font-awesome-solid:paint-roller"),
            ("bootstrap:tools", "font-awesome-solid:paperclip"),
            ("bootstrap:tools", "lucide:pin"),
            ("bootstrap:tools", "font-awesome-solid:fire-extinguisher"),
            ("bootstrap:tools", "font-awesome-solid:spray-can"),
            ("bootstrap:tools", "font-awesome-solid:gears"),
            ("bootstrap:tools", "font-awesome-solid:compass-drafting"),
            ("bootstrap:tools", "lucide:cog"),
            ("bootstrap:tools", "font-awesome-solid:screwdriver"),
            ("bootstrap:tools", "font-awesome-solid:toolbox"),
            ("bootstrap:tools", "font-awesome-solid:life-ring"),
            ("bootstrap:tools", "font-awesome-solid:mortar-pestle"),
            ("bootstrap:tools", "font-awesome-solid:weight-hanging"),
            ("bootstrap:tools", "font-awesome-solid:oil-well"),
            ("bootstrap:tools", "font-awesome-solid:trowel"),
            ("bootstrap:tools", "font-awesome-solid:trowel-bricks"),
            ("bootstrap:tools", "font-awesome-solid:pen-nib"),
            ("bootstrap:tools", "lucide:paintbrush-2"),
            ("bootstrap:tools", "font-awesome-solid:screwdriver-wrench"),
            ("bootstrap:tools", "font-awesome-solid:tape"),
            ("bootstrap:tools", "font-awesome-solid:bore-hole"),
            ("bootstrap:tools", "font-awesome-solid:cubes-stacked"),
            ("bootstrap:tools", "bootstrap:binoculars"),
            ("bootstrap:tools", "lucide:lasso"),
            ("bootstrap:tools", "lucide:gauge"),
            (
                "bootstrap:tools",
                "font-awesome-solid:arrow-up-from-water-pump",
            ),
            ("bootstrap:tools", "bootstrap:nut"),
            ("bootstrap:tools", "bootstrap:wrench-adjustable"),
            ("bootstrap:tools", "bootstrap:paint-bucket"),
            ("bootstrap:truck-flatbed", "font-awesome-solid:cart-flatbed"),
        ] {
            let left = candidates
                .iter()
                .find(|word| word.association.icon_key == left)
                .unwrap()
                .clone();
            let right = candidates
                .iter()
                .find(|word| word.association.icon_key == right)
                .unwrap()
                .clone();
            assert!(!compatible(&left, &right));
            assert!(!compatible(&right, &left));
            assert!(
                Round::new(
                    &[left, right],
                    2,
                    17,
                    GameConfig {
                        mistake_limit: MistakeLimit::Unlimited,
                        ..GameConfig::default()
                    }
                )
                .is_none()
            );
        }
        let wrench = candidates
            .iter()
            .find(|word| word.association.icon_key == "lucide:wrench")
            .unwrap()
            .clone();
        let hammer = candidates
            .iter()
            .find(|word| word.association.icon_key == "lucide:hammer")
            .unwrap()
            .clone();
        assert!(compatible(&wrench, &hammer));
        assert!(
            Round::new(
                &[wrench, hammer],
                2,
                17,
                GameConfig {
                    mistake_limit: MistakeLimit::Unlimited,
                    ..GameConfig::default()
                }
            )
            .is_some()
        );
    }
}
