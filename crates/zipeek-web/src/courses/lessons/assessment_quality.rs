use super::assessment::AssessmentItem;
use std::collections::BTreeSet;

fn normalized_choice(choice: &str) -> String {
    choice
        .chars()
        .filter(|ch| {
            !ch.is_whitespace()
                && !matches!(
                    *ch,
                    '。' | '？'
                        | '?'
                        | '！'
                        | '!'
                        | '，'
                        | ','
                        | '、'
                        | '；'
                        | ';'
                        | '：'
                        | ':'
                        | '．'
                        | '.'
                )
        })
        .flat_map(char::to_lowercase)
        .collect()
}

pub fn validate_item_quality(item: &AssessmentItem) -> Result<(), &'static str> {
    if item.correct >= item.choices.len() {
        return Err("correct choice index outside answer choices");
    }
    if item.prompt.trim().is_empty() || item.rationale.trim().is_empty() {
        return Err("empty assessment prompt or rationale");
    }
    let normalized: BTreeSet<String> = item
        .choices
        .iter()
        .map(|choice| normalized_choice(choice))
        .collect();
    if normalized.contains("") || normalized.len() != item.choices.len() {
        return Err("blank or equivalent assessment choices");
    }
    Ok(())
}

