use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthoredOptions {
    pub cloze_meaning: bool,
    pub cloze_grammar: u8,
    pub cloze_mode: u8,
    pub mistake_meaning: bool,
    pub mistake_mode: u8,
    pub dictation_replays: u8,
    pub dictation_strict: bool,
    pub speaking_pinyin: bool,
    pub speaking_meaning: bool,
}
impl Default for AuthoredOptions {
    fn default() -> Self {
        Self {
            cloze_meaning: true,
            cloze_grammar: 0,
            cloze_mode: 0,
            mistake_meaning: true,
            mistake_mode: 0,
            dictation_replays: 0,
            dictation_strict: false,
            speaking_pinyin: true,
            speaking_meaning: true,
        }
    }
}
impl AuthoredOptions {
    pub fn cloze_uses_tiles(self, seed: u64) -> bool {
        self.cloze_mode == 1 || (self.cloze_mode == 2 && seed % 2 == 0)
    }

    pub fn mistake_requires_repair(self, seed: u64) -> bool {
        self.mistake_mode == 0 || (self.mistake_mode == 2 && seed % 2 == 0)
    }

    pub fn valid(self) -> bool {
        self.mistake_mode <= 2
            && self.cloze_mode <= 2
            && self.cloze_grammar <= 2
            && self.dictation_replays <= 3
    }
}
