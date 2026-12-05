#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentenceDraftError {
    InvalidText,
    MissingHanzi,
    InvalidContext,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentenceDraft {
    hanzi: String,
    intended_meaning: Option<String>,
}

impl SentenceDraft {
    pub const MAX_TEXT_CHARS: usize = 500;
    pub const MAX_CONTEXT_CHARS: usize = 1000;

    pub fn new(hanzi: &str, intended_meaning: Option<&str>) -> Result<Self, SentenceDraftError> {
        let hanzi = hanzi.trim();
        if hanzi.is_empty()
            || hanzi.chars().count() > Self::MAX_TEXT_CHARS
            || hanzi.chars().any(char::is_control)
        {
            return Err(SentenceDraftError::InvalidText);
        }
        if !hanzi.chars().any(|ch| matches!(ch as u32, 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x2ffff | 0x30000..=0x323af)) {
            return Err(SentenceDraftError::MissingHanzi);
        }
        let intended_meaning = intended_meaning
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if intended_meaning.is_some_and(|value| {
            value.chars().count() > Self::MAX_CONTEXT_CHARS || value.chars().any(char::is_control)
        }) {
            return Err(SentenceDraftError::InvalidContext);
        }
        Ok(Self {
            hanzi: hanzi.to_owned(),
            intended_meaning: intended_meaning.map(str::to_owned),
        })
    }

    pub fn hanzi(&self) -> &str {
        &self.hanzi
    }

    pub fn intended_meaning(&self) -> Option<&str> {
        self.intended_meaning.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_exact_inner_text_and_context() {
        let draft = SentenceDraft::new("  我去 北京。 ", Some(" I am going to Beijing. ")).unwrap();
        assert_eq!(draft.hanzi(), "我去 北京。");
        assert_eq!(draft.intended_meaning(), Some("I am going to Beijing."));
        assert_eq!(
            SentenceDraft::new("hello", None),
            Err(SentenceDraftError::MissingHanzi)
        );
        assert_eq!(
            SentenceDraft::new("我\n去", None),
            Err(SentenceDraftError::InvalidText)
        );
    }
}
