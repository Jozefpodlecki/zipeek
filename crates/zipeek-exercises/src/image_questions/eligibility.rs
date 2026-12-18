use std::collections::BTreeSet;

use zipeek_core::*;

use super::model::*;

pub fn visual_subject_for_gloss(gloss: &str, parts_of_speech: &[String]) -> Option<String> {
    if !parts_of_speech
        .iter()
        .any(|kind| matches!(kind.as_str(), "noun" | "noun_morpheme"))
        || parts_of_speech
            .iter()
            .any(|kind| matches!(kind.as_str(), "idiom" | "fixed_expression"))
    {
        return None;
    }
    visual_name(gloss)
}

pub fn visual_prompt_for_subject(subject: &str) -> String {
    format!(
        "Simple centered illustration of {subject}, isolated on a neutral plain background. Clear recognizable subject, uniform educational illustration style. No text, captions, letters, symbols, logos or watermark."
    )
}

pub(crate) fn visual_name(text: &str) -> Option<String> {
    let primary = text.split([';', '|']).next()?.trim();
    if primary.len() > 48
        || ['(', ')', '/', ':']
            .iter()
            .any(|character| primary.contains(*character))
        || primary
            .chars()
            .any(|character| character.is_control() || character.is_ascii_digit())
    {
        return None;
    }
    let name = primary
        .strip_prefix("a ")
        .or_else(|| primary.strip_prefix("an "))
        .or_else(|| primary.strip_prefix("the "))
        .unwrap_or(primary)
        .trim_matches(|character: char| matches!(character, '.' | ',' | ' '));
    let lower = name.to_ascii_lowercase();
    if name.is_empty()
        || name.split_whitespace().count() > 3
        || !name
            .chars()
            .all(|character| character.is_ascii_alphabetic() || matches!(character, ' ' | '-'))
    {
        return None;
    }
    const NON_VISUAL: [&str; 36] = [
        "classifier",
        "particle",
        "measure word",
        "surname",
        "prefix",
        "suffix",
        "variant",
        "abbreviation",
        "idiom",
        "phrase",
        "expression",
        "concept",
        "meaning",
        "belief",
        "decision",
        "determination",
        "thought",
        "knowledge",
        "understanding",
        "emotion",
        "feeling",
        "ability",
        "level",
        "rank",
        "status",
        "subordinate",
        "glance",
        "look",
        "silence",
        "nothing",
        "anything",
        "something",
        "person",
        "people",
        "thing",
        "someone",
    ];
    if lower.starts_with("to ")
        || lower.starts_with("not ")
        || lower.starts_with("be ")
        || lower.starts_with("being ")
        || lower.starts_with("without ")
        || NON_VISUAL.iter().any(|marker| lower.contains(marker))
    {
        return None;
    }
    Some(lower)
}

pub fn candidates_from_dictionary(words: &[Word]) -> Vec<VisualWord> {
    words
        .iter()
        .filter(|word| {
            !word
                .part_of_speech
                .iter()
                .any(|kind| matches!(kind, PartOfSpeech::Idiom | PartOfSpeech::FixedExpression))
                && word
                    .part_of_speech
                    .iter()
                    .any(|kind| matches!(kind, PartOfSpeech::Noun | PartOfSpeech::NounMorpheme))
        })
        .filter_map(|word| {
            let english = visual_name(word.english.as_deref()?)?;
            Some(VisualWord {
            assessed: None,
                id: word.id.as_i32(),
                hanzi: word.simplified.clone(),
                english,
            })
        })
        .collect()
}

fn concept_family(name: &str) -> &str {
    match name {
        "puppy" | "puppies" | "dogs" => "dog",
        "kitten" | "kittens" | "cats" => "cat",
        "automobile" | "automobiles" | "cars" | "vehicle" | "vehicles" | "taxi" => "car",
        "bicycles" | "bike" | "bikes" => "bicycle",
        "flower" | "flowers" => "flower",
        "trees" => "tree",
        "river" | "stream" | "streams" => "river",
        "desk" | "desks" | "tables" => "table",
        "house" | "home" | "houses" => "house",
        "bird" | "birds" => "bird",
        "mountain" | "mountains" => "mountain",
        "book" | "books" => "book",
        _ => name,
    }
}

pub(crate) fn confusable(a: &str, b: &str) -> bool {
    let a = concept_family(a);
    let b = concept_family(b);
    a == b
        || a.split_whitespace()
            .all(|word| b.split_whitespace().any(|other| word == other))
        || b.split_whitespace()
            .all(|word| a.split_whitespace().any(|other| word == other))
}

pub(super) fn eligible_words(words: &[VisualWord]) -> Result<Vec<VisualWord>, ImageQuestionError> {
    let mut ids = BTreeSet::new();
    for word in words.iter().filter(|word| word.id > 0) {
        if !ids.insert(word.id) {
            return Err(ImageQuestionError::DuplicateWordId);
        }
    }
    let mut eligible = words
        .iter()
        .filter_map(|word| {
            if word.id <= 0 || word.hanzi.trim().is_empty() || word.hanzi.chars().count() > 36 {
                return None;
            }
            Some(VisualWord {
            assessed: word.assessed.clone(),
                id: word.id,
                hanzi: word.hanzi.trim().to_owned(),
                english: if let Some(visual) = &word.assessed {
                    if !visual.standalone() || word.english.trim().is_empty() || word.english.chars().count() > 160 { return None; }
                    word.english.trim().to_owned()
                } else { visual_name(&word.english)? },
            })
        })
        .collect::<Vec<_>>();
    eligible.sort_by_key(|word| word.id);
    let mut seen_hanzi = BTreeSet::new();
    eligible.retain(|word| seen_hanzi.insert(word.hanzi.clone()));
    Ok(eligible)
}
