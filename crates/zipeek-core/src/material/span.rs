use serde::{Deserialize, Deserializer, Serialize, de::Error};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct TextSpan {
    start: u32,
    end: u32,
}

impl TextSpan {
    pub const fn new(start: u32, end: u32) -> Option<Self> {
        if start < end {
            Some(Self { start, end })
        } else {
            None
        }
    }

    pub const fn start(self) -> u32 {
        self.start
    }

    pub const fn end(self) -> u32 {
        self.end
    }

    pub fn matches(self, text: &str, surface: &str) -> bool {
        let mut source = text.chars().skip(self.start as usize);
        let mut expected = surface.chars();
        for _ in self.start..self.end {
            match (source.next(), expected.next()) {
                (Some(actual), Some(expected)) if actual == expected => {}
                _ => return false,
            }
        }
        expected.next().is_none()
    }
}

impl<'de> Deserialize<'de> for TextSpan {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct WireSpan {
            start: u32,
            end: u32,
        }
        let value = WireSpan::deserialize(deserializer)?;
        Self::new(value.start, value.end)
            .ok_or_else(|| D::Error::custom("Expected a nonempty half-open Unicode scalar span"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_use_scalars_and_match_exact_occurrences() {
        let text = "a\u{20000}a";
        assert!(TextSpan::new(1, 2).unwrap().matches(text, "\u{20000}"));
        assert!(TextSpan::new(2, 3).unwrap().matches(text, "a"));
        assert!(!TextSpan::new(1, 3).unwrap().matches(text, "\u{20000}"));
        assert!(!TextSpan::new(3, 4).unwrap().matches(text, "a"));
        assert!(TextSpan::new(2, 2).is_none());
        assert!(TextSpan::new(2, 1).is_none());
    }
}
