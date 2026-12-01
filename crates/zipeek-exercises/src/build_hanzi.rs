use zipeek_core::{Word, seeded_random::SeededRandom, hanzi_composition::{Decomposition, is_component_glyph}};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Puzzle {
    pub word: Word,
    pub target_index: usize,
    pub decomposition: Decomposition,
    pub bank: Vec<char>,
}

impl Puzzle {
    pub fn masked_word(&self) -> String {
        self.word.simplified.chars().enumerate().map(|(index, character)| {
            if index == self.target_index { '＿' } else { character }
        }).collect()
    }
}

pub fn generate(words: &[Word], decompositions: &[Decomposition], distractors: &[char], seed: u64) -> Option<Puzzle> {
    let mut eligible = Vec::new();
    let mut words: Vec<_> = words.iter().collect();
    words.sort_by_key(|word| word.id);
    for word in words {
        if word.english.as_deref().is_none_or(|text| text.trim().is_empty()) || word.pinyin.trim().is_empty() {
            continue;
        }
        for (index, character) in word.simplified.chars().enumerate() {
            if let Some(decomposition) = decompositions.iter().find(|item| item.character() == character) {
                eligible.push((word, index, decomposition));
            }
        }
    }
    if eligible.is_empty() {
        return None;
    }
    let mut rng = SeededRandom::new(seed);
    let (word, target_index, decomposition) = eligible[rng.index(eligible.len())];
    let mut bank: Vec<_> = decomposition.parts().collect();
    let mut distractors: Vec<_> = distractors.iter().copied().filter(|part| is_component_glyph(*part) && !bank.contains(part) && *part != decomposition.character()).collect();
    distractors.sort_unstable();
    distractors.dedup();
    if distractors.len() < 4 - bank.len() { return None; }
    rng.shuffle(&mut distractors);
    bank.extend(distractors.into_iter().take(4 - bank.len()));
    rng.shuffle(&mut bank);
    Some(Puzzle { word: word.clone(), target_index, decomposition: decomposition.clone(), bank })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Assembly {
    selected: Vec<Option<usize>>,
    active: Option<usize>,
    verdict: Option<bool>,
}

impl Assembly {
    pub fn selected(&self) -> &[Option<usize>] { &self.selected }
    pub fn tile_at(&self, slot: usize) -> Option<usize> { self.selected.get(slot).copied().flatten() }
    pub fn active_slot(&self, puzzle: &Puzzle) -> Option<usize> {
        self.active.or_else(|| (0..puzzle.decomposition.slots().len()).find(|&slot| self.tile_at(slot).is_none()))
    }
    pub fn verdict(&self) -> Option<bool> { self.verdict }
    pub fn ready(&self, puzzle: &Puzzle) -> bool {
        self.verdict.is_none() && self.selected.len() == puzzle.decomposition.slots().len() && self.selected.iter().all(Option::is_some)
    }
    pub fn select(&mut self, puzzle: &Puzzle, tile: usize) {
        if self.verdict.is_some() || tile >= puzzle.bank.len() || self.selected.contains(&Some(tile)) { return; }
        if let Some(slot) = self.active_slot(puzzle) {
            self.selected.resize(puzzle.decomposition.slots().len(), None);
            self.selected[slot] = Some(tile);
            self.active = None;
        }
    }
    pub fn activate(&mut self, puzzle: &Puzzle, slot: usize) {
        if self.verdict.is_some() || slot >= puzzle.decomposition.slots().len() { return; }
        self.selected.resize(puzzle.decomposition.slots().len(), None);
        self.selected[slot] = None;
        self.active = Some(slot);
    }
    pub fn reset(&mut self) {
        if self.verdict.is_none() { self.selected.clear(); self.active = None; }
    }
    pub fn check(&mut self, puzzle: &Puzzle) {
        if self.ready(puzzle) {
            self.verdict = Some(self.selected.iter().filter_map(|&index| index.map(|i| puzzle.bank[i])).eq(puzzle.decomposition.parts()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_core::{WordId, hanzi_composition::{ComponentSlot, SlotBounds}};

    fn catalogue() -> Vec<Decomposition> {
        [('超', vec!['走', '刀', '口']), ('林', vec!['木', '木']), ('好', vec!['女', '子'])].into_iter().map(|(character, parts)| {
            let width = 1000 / parts.len() as u16;
            let slots = parts.into_iter().enumerate().map(|(index, glyph)| ComponentSlot { glyph, bounds: SlotBounds::new(index as u16 * width, 0, width, 1000).unwrap() }).collect();
            Decomposition::new(character, slots).unwrap()
        }).collect()
    }

    fn generate_fixture(words: &[Word], seed: u64) -> Option<Puzzle> {
        generate(words, &catalogue(), &['女', '口', '木', '子', '刀', '走', '日'], seed)
    }

    fn word(text: &str) -> Word {
        Word { id: WordId::try_from(1_i64).unwrap(), simplified: text.into(), traditional: None, pinyin: "chāoshì".into(), pinyin_numeric: None, english: Some("supermarket".into()), part_of_speech: vec![], hsk2_level: None, hsk3_level: None, frequency: None }
    }

    #[test]
    fn supermarket_is_seeded_and_masked() {
        let words = [word("超市")];
        let puzzle = generate_fixture(&words, 42).unwrap();
        assert_eq!(puzzle, generate_fixture(&words, 42).unwrap());
        assert_eq!(puzzle.masked_word(), "＿市");
        assert_eq!(puzzle.decomposition.parts().collect::<Vec<_>>(), ['走', '刀', '口']);
        assert_eq!(puzzle.bank.len(), 4);
        assert!(generate_fixture(&[word("一")], 42).is_none());
    }

    #[test]
    fn selection_reset_and_verdict_preserve_tile_identity() {
        let puzzle = generate_fixture(&[word("林")], 12).unwrap();
        let correct: Vec<_> = puzzle.bank.iter().enumerate().filter_map(|(i, &part)| (part == '木').then_some(i)).collect();
        let mut state = Assembly::default();
        state.select(&puzzle, correct[0]);
        state.select(&puzzle, correct[0]);
        state.select(&puzzle, usize::MAX);
        state.check(&puzzle);
        assert_eq!(state.verdict(), None);
        state.reset();
        assert!(state.selected().is_empty());
        for index in correct { state.select(&puzzle, index); }
        state.check(&puzzle);
        assert_eq!(state.verdict(), Some(true));
        state.reset();
        assert_eq!(state.selected().len(), 2);
    }

    #[test]
    fn replacing_middle_slot_preserves_neighbors() {
        let puzzle = generate_fixture(&[word("超")], 42).unwrap();
        let mut state = Assembly::default();
        for part in ['走', '刀', '口'] {
            state.select(&puzzle, puzzle.bank.iter().position(|&tile| tile == part).unwrap());
        }
        let before = state.selected().to_vec();
        state.activate(&puzzle, 1);
        assert_eq!(state.active_slot(&puzzle), Some(1));
        assert_eq!(state.tile_at(0), before[0]);
        assert_eq!(state.tile_at(2), before[2]);
        assert!(!state.ready(&puzzle));
        state.select(&puzzle, before[1].unwrap());
        assert_eq!(state.selected(), before.as_slice());
        state.check(&puzzle);
        assert_eq!(state.verdict(), Some(true));
    }

    #[test]
    fn empty_slots_can_be_filled_out_of_order() {
        let puzzle = generate_fixture(&[word("超")], 42).unwrap();
        let mut state = Assembly::default();
        let tile = puzzle.bank.iter().position(|&part| part == '口').unwrap();
        state.activate(&puzzle, 2);
        state.select(&puzzle, tile);
        assert_eq!(state.tile_at(2), Some(tile));
        assert_eq!(state.active_slot(&puzzle), Some(0));
        state.activate(&puzzle, usize::MAX);
        assert_eq!(state.active_slot(&puzzle), Some(0));
        state.select(&puzzle, tile);
        assert_eq!(state.tile_at(0), None);
        state.reset();
        assert_eq!(state.tile_at(2), None);
        assert_eq!(state.active_slot(&puzzle), Some(0));
    }

    #[test]
    fn reversed_components_fail() {
        let puzzle = generate_fixture(&[word("好")], 12).unwrap();
        let mut state = Assembly::default();
        for part in ['子', '女'] {
            state.select(&puzzle, puzzle.bank.iter().position(|&tile| tile == part).unwrap());
        }
        state.check(&puzzle);
        assert_eq!(state.verdict(), Some(false));
    }

    #[test]
    fn missing_corpus_or_distractors_excludes_puzzle() {
        assert!(generate(&[word("超")], &[], &['日'], 1).is_none());
        assert!(generate(&[word("超")], &catalogue(), &[], 1).is_none());
    }
}
