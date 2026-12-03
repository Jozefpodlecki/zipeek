use serde::{Deserialize, Serialize};
use zipeek_pedagogy::grammar::catalogue::{GRAMMAR_PATTERNS, GrammarPattern};

pub(crate) fn grammar_entries() -> impl Iterator<Item = GrammarPattern> {
    GRAMMAR_PATTERNS.iter().copied()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GrammarSelection {
    bits: [u32; 26],
}

impl GrammarSelection {
    pub fn all(self) -> bool {
        self.bits.iter().all(|bits| *bits == 0)
    }
    pub fn contains(self, id: u16) -> bool {
        self.bits
            .get(usize::from(id) / 32)
            .is_some_and(|bits| *bits & (1_u32 << (id % 32)) != 0)
    }
    pub fn toggle(mut self, id: u16) -> Self {
        if grammar_entries().any(|entry| entry.id == id) {
            self.bits[usize::from(id) / 32] ^= 1_u32 << (id % 32);
        }
        self
    }
    pub fn valid(self) -> bool {
        let mut allowed = [0_u32; 26];
        for entry in grammar_entries() {
            allowed[usize::from(entry.id) / 32] |= 1_u32 << (entry.id % 32);
        }
        self.bits
            .iter()
            .zip(allowed)
            .all(|(bits, allowed)| *bits & !allowed == 0)
    }
    pub fn effective(self) -> impl Iterator<Item = GrammarPattern> {
        grammar_entries().filter(move |entry| self.all() || self.contains(entry.id))
    }
    pub fn pick(self, seed: u64) -> Option<GrammarPattern> {
        if !self.valid() {
            return None;
        }
        let count = self.effective().count();
        if count == 0 {
            return None;
        }
        self.effective().nth((seed % count as u64) as usize)
    }
}

