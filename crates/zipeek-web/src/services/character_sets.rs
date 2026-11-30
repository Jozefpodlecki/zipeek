use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const STORAGE_KEY: &str = "zipeek.character_study_sets";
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
                StudyKind::Character if item.identity.chars().count() != 1
                    || item.glyph != item.identity =>
                {
                    return Err("Invalid character identity".to_owned());
                }
                StudyKind::Radical
                    if item.identity.parse::<u16>().ok().is_none_or(|number| !(1..=214).contains(&number)) =>
                {
                    return Err("Invalid radical identity".to_owned());
                }
                _ => {}
            }
        }
    }
    Ok(())
}

pub fn decode(raw: &str) -> Result<Vec<CharacterStudySet>, String> {
    let sets: Vec<CharacterStudySet> = serde_json::from_str(raw)
        .map_err(|error| format!("Invalid character study sets: {error}"))?;
    validate(&sets)?;
    Ok(sets)
}

pub fn read() -> Result<Vec<CharacterStudySet>, String> {
    let storage = web_sys::window()
        .ok_or("Browser storage is unavailable")?
        .local_storage()
        .map_err(|_| "Cannot access study set storage")?
        .ok_or("Study set storage is disabled")?;
    match storage.get_item(STORAGE_KEY).map_err(|_| "Cannot read study sets")? {
        Some(raw) => decode(&raw),
        None => Ok(Vec::new()),
    }
}

pub fn save(sets: &[CharacterStudySet]) -> Result<(), String> {
    validate(sets)?;
    let storage = web_sys::window()
        .ok_or("Browser storage is unavailable")?
        .local_storage()
        .map_err(|_| "Cannot access study set storage")?
        .ok_or("Study set storage is disabled")?;
    let json = serde_json::to_string(sets).map_err(|error| error.to_string())?;
    storage.set_item(STORAGE_KEY, &json).map_err(|_| "Cannot save study sets".to_owned())
}

pub fn acquire(sets: &[CharacterStudySet], set: CharacterStudySet) -> Result<Vec<CharacterStudySet>, String> {
    if sets.iter().any(|existing| existing.id == set.id) {
        return Err("This collection is already acquired".to_owned());
    }
    let mut next = sets.to_vec();
    next.push(set);
    validate(&next)?;
    save(&next)?;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn characters_and_radicals_remain_distinct() {
        let sets = vec![
            CharacterStudySet { id: "c-0-0".into(), title: "Characters".into(), kind: StudyKind::Character, items: vec![StudyItem { identity: "水".into(), glyph: "水".into(), answer: "Water".into() }] },
            CharacterStudySet { id: "r-0".into(), title: "Radicals".into(), kind: StudyKind::Radical, items: vec![StudyItem { identity: "85".into(), glyph: "水".into(), answer: "Radical 85".into() }] },
        ];
        validate(&sets).unwrap();
        assert_eq!(decode(&serde_json::to_string(&sets).unwrap()).unwrap(), sets);
    }

    #[test]
    fn duplicate_identity_is_rejected() {
        let set = CharacterStudySet { id: "r-0".into(), title: "Radicals".into(), kind: StudyKind::Radical, items: vec![StudyItem { identity: "85".into(), glyph: "水".into(), answer: "Radical 85".into() }] };
        assert!(validate(&[set.clone(), set]).is_err());
    }
}
