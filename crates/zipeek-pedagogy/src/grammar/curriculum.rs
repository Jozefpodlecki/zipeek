pub const AUTHORED_GRAMMAR_SLUGS: [&str; 5] = [
    "intro",
    "time-place",
    "possession-quantity",
    "descriptions",
    "wants-abilities",
];

pub fn authored_grammar_slug(region: usize) -> Option<&'static str> {
    region
        .checked_sub(1)
        .and_then(|index| AUTHORED_GRAMMAR_SLUGS.get(index).copied())
}

pub fn authored_grammar_region_from_slug(slug: &str) -> Option<usize> {
    AUTHORED_GRAMMAR_SLUGS
        .iter()
        .position(|candidate| *candidate == slug)
        .map(|index| index + 1)
}

pub fn authored_grammar_title_for_slug(slug: &str) -> Option<&'static str> {
    match authored_grammar_region_from_slug(slug)? {
        1 => Some(INTRO.title),
        2 => Some(TIME_PLACE.title),
        3 => Some(POSSESSION_QUANTITY.title),
        4 => Some(DESCRIPTIONS.title),
        5 => Some(WANTS_ABILITIES.title),
        _ => None,
    }
}

#[cfg(test)]
mod route_slug_tests {
    use super::*;

    #[test]
    fn published_grammar_slugs_are_unique_and_reversible() {
        for region in 1..=AUTHORED_GRAMMAR_SLUGS.len() {
            let slug = authored_grammar_slug(region).unwrap();
            assert_eq!(authored_grammar_region_from_slug(slug), Some(region));
            assert!(authored_grammar_title_for_slug(slug).is_some());
        }
        assert_eq!(authored_grammar_slug(0), None);
        assert_eq!(authored_grammar_slug(6), None);
        assert_eq!(authored_grammar_region_from_slug("unknown"), None);
        assert_eq!(authored_grammar_region_from_slug("../intro"), None);
    }
}

#[derive(Clone, Copy)]
pub struct GrammarPoint {
    pub label: &'static str,
    pub explanation: &'static str,
    pub example: &'static str,
    pub translation: &'static str,
}

pub struct GrammarCourse {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub points: &'static [GrammarPoint],
}

pub struct GuidedQuestion {
    pub prompt: &'static str,
    pub choices: [&'static str; 3],
    pub correct: usize,
    pub rationale: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/grammar_courses.rs"));
include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/generated/grammar_guided_questions.rs"
));

pub fn authored_grammar_region(
    order: usize,
) -> Option<(&'static GrammarCourse, &'static [GuidedQuestion])> {
    match order {
        1 => Some((&INTRO, &INTRO_CHECKS)),
        2 => Some((&TIME_PLACE, &TIME_PLACE_CHECKS)),
        3 => Some((&POSSESSION_QUANTITY, &POSSESSION_QUANTITY_CHECKS)),
        4 => Some((&DESCRIPTIONS, &DESCRIPTIONS_CHECKS)),
        5 => Some((&WANTS_ABILITIES, &WANTS_ABILITIES_CHECKS)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn introductory_course_is_authored_not_placeholder() {
        assert_eq!(INTRO.points.len(), 4);
        assert_eq!(INTRO_CHECKS.len(), 4);
        assert_eq!(TIME_PLACE.points.len(), 5);
        assert_eq!(TIME_PLACE_CHECKS.len(), 5);
        assert_eq!(authored_grammar_region(2).unwrap().0.id, "grammar-2");
        assert_eq!(authored_grammar_region(3).unwrap().0.id, "grammar-3");
        assert_eq!(POSSESSION_QUANTITY.points.len(), 5);
        assert_eq!(POSSESSION_QUANTITY_CHECKS.len(), 5);
        assert_eq!(authored_grammar_region(4).unwrap().0.id, "grammar-4");
        assert_eq!(authored_grammar_region(5).unwrap().0.id, "grammar-5");
        assert!(authored_grammar_region(6).is_none());
        for question in INTRO_CHECKS
            .into_iter()
            .chain(TIME_PLACE_CHECKS)
            .chain(POSSESSION_QUANTITY_CHECKS)
            .chain(DESCRIPTIONS_CHECKS)
            .chain(WANTS_ABILITIES_CHECKS)
        {
            assert!(question.correct < 3);
            assert!(question.choices.iter().all(|option| !option.is_empty()));
            let mut unique = BTreeSet::new();
            for choice in question.choices {
                assert!(unique.insert(choice));
            }
        }
    }
}
