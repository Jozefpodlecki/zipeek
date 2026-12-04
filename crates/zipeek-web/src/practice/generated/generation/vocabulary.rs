use zipeek_ai_protocol::SentenceVocabulary;
use zipeek_core::Word;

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
