use zipeek_ai_protocol::{SentenceVocabulary, saved_sentence_exercises::prepare_translation};
use zipeek_core::Word;
use zipeek_db::sentence_bank::SentenceRecord;
use zipeek_exercises::translation::configured_translation_direction;

use super::GeneratedInstance;

pub fn sentence_vocabulary(words: &[Word], seed: u64) -> Result<SentenceVocabulary, String> {
    let mut usable = words
        .iter()
        .filter(|word| {
            word.english
                .as_ref()
                .is_some_and(|meaning| !meaning.trim().is_empty())
        })
        .map(|word| (word.id.as_i32(), word.simplified.clone()))
        .collect::<Vec<_>>();
    usable.sort_by_key(|(id, _)| *id);
    if usable.is_empty() {
        return Err("The selected vocabulary contains no sentence candidates".to_owned());
    }
    SentenceVocabulary::new(
        "Practice selection".to_owned(),
        usable.into_iter().map(|(_, word)| word),
    )
    .map(|set| set.sampled(seed))
}

pub fn prepare_saved_translation(
    records: &[SentenceRecord],
    seed: u64,
    selected: &str,
    ordinal: usize,
) -> Result<GeneratedInstance, String> {
    let direction = configured_translation_direction(selected, ordinal)?;
    if records.is_empty() {
        return Err("No saved sentences".to_owned());
    }
    let start = (seed % records.len() as u64) as usize;
    for offset in 0..records.len() {
        let record = &records[(start + offset) % records.len()];
        let material = record.material().map_err(|error| error.to_string())?;
        if let Ok(sentence) = prepare_translation(material.content(), direction) {
            return Ok(GeneratedInstance::SentenceTranslation {
                sentence,
                contextual_scene: None,
            });
        }
    }
    Err("No saved sentence fits this translation direction and word-bank limits".to_owned())
}
