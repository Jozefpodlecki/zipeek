use super::super::character::assembled_answer;

pub(super) fn selection_is_correct(bank: &[char], selection: &[usize], expected: &str) -> bool {
    selection.len() == expected.chars().count()
        && selection
            .iter()
            .enumerate()
            .all(|(index, tile)| !selection[..index].contains(tile))
        && assembled_answer(bank, selection).is_some_and(|answer| answer == expected)
}

