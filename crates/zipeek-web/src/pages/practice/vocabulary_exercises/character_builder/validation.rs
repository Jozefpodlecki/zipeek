use super::super::character::assembled_answer;

pub(super) fn selection_is_correct(bank: &[char], selection: &[usize], expected: &str) -> bool {
    selection.len() == expected.chars().count()
        && selection
            .iter()
            .enumerate()
            .all(|(index, tile)| !selection[..index].contains(tile))
        && assembled_answer(bank, selection).is_some_and(|answer| answer == expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_complete_distinct_tiles_even_for_repeated_characters() {
        assert!(selection_is_correct(&['人', '人'], &[0, 1], "人人"));
        assert!(!selection_is_correct(&['人', '人'], &[0, 0], "人人"));
        assert!(!selection_is_correct(&['人', '人'], &[0], "人人"));
        assert!(!selection_is_correct(&['人', '人'], &[0, 2], "人人"));
    }
}
