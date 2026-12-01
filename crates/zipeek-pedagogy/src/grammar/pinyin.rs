pub fn example_pinyin(region: usize, point_index: usize) -> Option<&'static str> {
    let entries = GRAMMAR_PINYIN.get(region.checked_sub(1)?)?;
    entries.get(point_index).copied().flatten()
}

include!(concat!(env!("OUT_DIR"), "/grammar_pinyin.rs"));

#[cfg(test)]
mod tests {
    use crate::grammar::course;
    use super::*;

    #[test]
    fn matches_every_authored_course_and_point() {
        let mut count = 0;
        for region in 1..=100 {
            let course = course(region).expect("grammar course must exist");
            assert_eq!(GRAMMAR_PINYIN[region - 1].len(), course.points.len());
            for (point_index, pinyin) in GRAMMAR_PINYIN[region - 1].iter().enumerate() {
                assert!(
                    pinyin.is_some_and(|line| !line.trim().is_empty()),
                    "missing pronunciation for {region}:{point_index}"
                );
                count += 1;
            }
        }
        assert_eq!(count, 550);
        assert_eq!(example_pinyin(0, 0), None);
        assert_eq!(example_pinyin(101, 0), None);
        assert_eq!(example_pinyin(100, 99), None);
    }
}
