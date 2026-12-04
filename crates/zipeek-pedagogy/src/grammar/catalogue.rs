#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrammarPattern {
    pub id: u16,
    pub category_id: usize,
    pub category: &'static str,
    pub label: &'static str,
    pub pinyin: &'static str,
    pub explanation: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/grammar_catalogue.rs"));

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
