use super::completed::completed_course;

use super::curriculum::{GrammarCourse, GrammarPoint};

include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/generated/grammar_expansion_data.rs"));

pub fn expanded_course(region: usize) -> Option<&'static GrammarCourse> {
    match region {
        6..=20 => EXPANDED_COURSES.get(region - 6),
        21..=100 => completed_course(region),
        _ => None,
    }
}

pub fn expanded_course_by_id(id: &str) -> Option<&'static GrammarCourse> {
    let region = id.strip_prefix("grammar-")?.parse::<usize>().ok()?;
    let course = expanded_course(region)?;
    (course.id == id).then_some(course)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use super::*;
    #[test]
    fn new_courses_have_distinct_authored_patterns() {
        let mut labels = BTreeSet::new();
        assert_eq!(EXPANDED_COURSES.len(), 15);
        assert!(expanded_course_by_id("grammar-100").is_some());
        assert!(expanded_course_by_id("grammar-101").is_none());
        assert!(expanded_course_by_id("grammar-021").is_none());
        for (index, course) in EXPANDED_COURSES.iter().enumerate() {
            assert_eq!(course.id, format!("grammar-{}", index + 6));
            assert_eq!(course.points.len(), 5);
            for point in course.points {
                assert!(!point.explanation.is_empty());
                assert!(
                    point
                        .example
                        .chars()
                        .any(|c| ('\u{3400}'..='\u{9fff}').contains(&c))
                );
                assert!(!point.translation.is_empty());
                assert!(labels.insert((course.id, point.label)));
            }
        }
    }
}
