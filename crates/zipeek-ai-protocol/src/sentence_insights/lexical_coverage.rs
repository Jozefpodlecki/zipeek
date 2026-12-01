#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexicalCoverage {
    pub observed: usize,
    pub matched: usize,
    pub hsk_tagged: usize,
    pub ambiguous: usize,
    pub highest_verified_hsk3: Option<i32>,
}

impl LexicalCoverage {
    pub fn complete(&self) -> bool {
        self.observed > 0 && self.observed == self.matched && self.ambiguous == 0
    }

    pub fn scope_note(&self) -> &'static str {
        if self.observed == 0 {
            "No AI vocabulary candidates were supplied; lexical coverage cannot be estimated."
        } else if self.matched == 0 {
            "No suggested words could be verified against the dictionary."
        } else if !self.complete() {
            "Some suggested words are missing or ambiguous; this is not full sentence coverage."
        } else {
            "All suggested words matched dictionary entries; the AI word list may still omit tokens."
        }
    }
}

