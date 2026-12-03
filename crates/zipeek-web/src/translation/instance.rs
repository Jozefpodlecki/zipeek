use zipeek_ai_protocol::Sentence;
use zipeek_exercises::session::{ExerciseInstance, SessionError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TranslationInstanceError {
    InvalidTileOrder,
    Session(SessionError),
}

use zipeek_exercises::translation::TranslationDirection;

pub(crate) fn shuffled_bank_order(
    sentence: &Sentence,
    mut sample_index: impl FnMut(usize) -> Result<usize, String>,
) -> Result<Vec<usize>, String> {
    let mut order = (0..sentence.word_bank.len()).collect::<Vec<_>>();
    for index in (1..order.len()).rev() {
        let random = sample_index(index + 1)?.min(index);
        order.swap(index, random);
    }
    if order
        .iter()
        .map(|index| &sentence.word_bank[*index])
        .eq(sentence.solution.iter())
    {
        if let Some(different) = (1..order.len())
            .find(|index| sentence.word_bank[order[*index]] != sentence.word_bank[order[0]])
        {
            order.swap(0, different);
        }
    }
    Ok(order)
}

pub(crate) fn canonical_tile_positions(
    word_bank: &[String],
    solution: &[String],
) -> Vec<Option<usize>> {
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

pub(crate) fn visible_instance(
    sentence: &Sentence,
    direction: TranslationDirection,
    order: &[usize],
    instance_id: String,
) -> Result<ExerciseInstance, TranslationInstanceError> {
    if order.len() != sentence.word_bank.len() {
        return Err(TranslationInstanceError::InvalidTileOrder);
    }
    let mut seen = vec![false; sentence.word_bank.len()];
    for &index in order {
        let Some(slot) = seen.get_mut(index) else {
            return Err(TranslationInstanceError::InvalidTileOrder);
        };
        if *slot {
            return Err(TranslationInstanceError::InvalidTileOrder);
        }
        *slot = true;
    }
    let source = match direction {
        TranslationDirection::ChineseToEnglish => &sentence.chinese,
        TranslationDirection::EnglishToChinese => &sentence.english,
    };
    let visible_tiles = order
        .iter()
        .enumerate()
        .map(|(id, index)| {
            serde_json::json!({"id": format!("T{id}"), "text": sentence.word_bank[*index]})
        })
        .collect::<Vec<_>>();
    let visible_input = serde_json::json!({
        "direction": direction.code(),
        "source": source,
        "tiles": visible_tiles,
    })
    .to_string();
    ExerciseInstance::new(instance_id, "sentence-translation", visible_input)
        .map_err(TranslationInstanceError::Session)
}

