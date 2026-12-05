use serde::Deserialize;

include!("functions.rs");

macro_rules! define_functions {
    ($($variant:ident => $key:literal,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
        pub enum GrammarFunction {
            $(#[serde(rename = $key)] $variant,)*
        }

        impl GrammarFunction {
            pub const fn key(self) -> &'static str {
                match self { $(Self::$variant => $key,)* }
            }
        }
    };
}

grammar_functions!(define_functions);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrammarPattern {
    pub id: u16,
    pub category_id: usize,
    pub category: &'static str,
    pub label: &'static str,
    pub pinyin: &'static str,
    pub explanation: &'static str,
    pub short_label: Option<&'static str>,
    pub pattern: Option<&'static str>,
    pub function: Option<GrammarFunction>,
    pub example: Option<(&'static str, &'static str)>,
}

include!(concat!(env!("OUT_DIR"), "/grammar_catalogue.rs"));

pub fn pattern_by_id(id: u16) -> Option<&'static GrammarPattern> {
    GRAMMAR_PATTERNS
        .binary_search_by_key(&id, |entry| entry.id)
        .ok()
        .map(|index| &GRAMMAR_PATTERNS[index])
}

pub fn course_pattern_id(region: usize, ordinal: usize) -> Option<u16> {
    let id = u16::try_from(
        region
            .checked_sub(1)?
            .checked_mul(8)?
            .checked_add(ordinal)?,
    )
    .ok()?;
    if ordinal >= 8 {
        return None;
    }
    let index = COURSE_PATTERN_IDS
        .binary_search_by_key(&id, |(lesson, _)| *lesson)
        .ok()?;
    Some(COURSE_PATTERN_IDS[index].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curated_presentation_is_complete_for_each_enriched_pattern() {
        assert_eq!(
            GRAMMAR_PATTERNS
                .iter()
                .filter(|entry| entry.function.is_some())
                .count(),
            111
        );
        assert!(GRAMMAR_PATTERNS.iter().all(|entry| {
            entry.function.is_some() == entry.short_label.is_some()
                && entry.short_label.is_some() == entry.pattern.is_some()
        }));
        let negative = pattern_by_id(26).unwrap();
        assert_eq!(negative.function, Some(GrammarFunction::Negation));
        assert_eq!(negative.short_label, Some("不 + Adj"));
        assert!(negative.example.is_some());
        assert!(pattern_by_id(176).unwrap().function.is_none());
    }

    #[test]
    fn canonical_patterns_and_course_links_are_valid() {
        assert_eq!(GRAMMAR_PATTERNS.len(), 543);
        assert!(
            GRAMMAR_PATTERNS
                .windows(2)
                .all(|pair| pair[0].id < pair[1].id)
        );
        assert_eq!(COURSE_PATTERN_IDS.len(), 550);
        assert!(COURSE_PATTERN_IDS.iter().all(|(_, pattern)| {
            GRAMMAR_PATTERNS
                .binary_search_by_key(pattern, |entry| entry.id)
                .is_ok()
        }));
        assert_eq!(course_pattern_id(70, 0), Some(128));
        assert_eq!(course_pattern_id(0, 0), None);
        assert_eq!(course_pattern_id(1, 8), None);
        assert!(GRAMMAR_PATTERNS.iter().any(|entry| entry.id == 825));
    }
}
