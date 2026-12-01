pub use super::curriculum::GRAMMAR_REGION_PLAN;

pub fn planned_title(region: usize) -> Option<&'static str> {
    region
        .checked_sub(1)
        .and_then(|index| GRAMMAR_REGION_PLAN.get(index).copied())
}

#[cfg(test)]
mod tests {
    use super::super::curriculum::authored_grammar_region;
    use super::super::expansion::expanded_course;
    use std::collections::BTreeSet;
    use super::*;
    #[test]
    fn exactly_one_hundred_named_regions() {
        assert_eq!(GRAMMAR_REGION_PLAN.len(), 100);
        assert!(GRAMMAR_REGION_PLAN.iter().all(|title| !title.is_empty()));
        assert_eq!(planned_title(100), Some("Grammar consolidation and review"));
        let mut labels = BTreeSet::new();
        let mut examples = BTreeSet::new();
        let mut total = 0;
        for region in 1..=100 {
            let course = if region <= 5 {
                authored_grammar_region(region).map(|(course, _)| course)
            } else {
                expanded_course(region)
            }
            .unwrap_or_else(|| panic!("Missing authored Grammar course for region {region}"));
            assert_eq!(course.id, format!("grammar-{region}"));
            for point in course.points {
                total += 1;
                assert!(
                    labels.insert(point.label),
                    "Duplicate pattern label: {}",
                    point.label
                );
                assert!(
                    examples.insert(point.example),
                    "Duplicate example: {}",
                    point.example
                );
                assert!(!point.explanation.is_empty());
                assert!(!point.translation.is_empty());
            }
        }
        assert_eq!(total, 550);
    }
}
