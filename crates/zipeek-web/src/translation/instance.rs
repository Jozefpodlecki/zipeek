pub fn canonical_tile_positions(word_bank: &[String], solution: &[String]) -> Vec<Option<usize>> {
    let mut positions = vec![None; word_bank.len()];
    for (position, word) in solution.iter().enumerate() {
        if let Some(index) = word_bank
            .iter()
            .enumerate()
            .position(|(index, tile)| tile == word && positions[index].is_none())
        {
            positions[index] = Some(position);
        }
    }
    positions
}
