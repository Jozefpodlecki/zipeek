use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
const MAX_SETS: usize = 4000;
const MAX_ITEMS: usize = 100;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StudyKind {
    Character,
    Radical,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StudyItem {
    pub identity: String,
    pub glyph: String,
    pub answer: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterStudySet {
    pub id: String,
    pub title: String,
    pub kind: StudyKind,
    pub items: Vec<StudyItem>,
}

pub fn validate(sets: &[CharacterStudySet]) -> Result<(), String> {
    if sets.len() > MAX_SETS {
        return Err("Too many character study sets".to_owned());
    }
    let mut identifiers = BTreeSet::new();
    for set in sets {
        if set.id.is_empty() || set.id.len() > 80 || !identifiers.insert(set.id.as_str()) {
            return Err("Duplicate or invalid character set ID".to_owned());
        }
        if set.title.trim().is_empty() || set.title.chars().count() > 80 {
            return Err("Invalid character set title".to_owned());
        }
        if set.items.is_empty() || set.items.len() > MAX_ITEMS {
            return Err("Invalid character set size".to_owned());
        }
        let mut item_ids = BTreeSet::new();
        for item in &set.items {
            if item.glyph.is_empty()
                || item.answer.trim().is_empty()
                || !item_ids.insert(item.identity.as_str())
            {
                return Err("Invalid or repeated study item".to_owned());
            }
            match set.kind {
                StudyKind::Character
                    if item.identity.chars().count() != 1 || item.glyph != item.identity =>
                {
                    return Err("Invalid character identity".to_owned());
                }
                StudyKind::Radical
                    if item
                        .identity
                        .parse::<u16>()
                        .ok()
                        .is_none_or(|number| !(1..=214).contains(&number)) =>
                {
                    return Err("Invalid radical identity".to_owned());
                }
                _ => {}
            }
        }
    }
    Ok(())
}
