use crate::character_sets::CharacterStudySet;
use crate::character_sets::StudyItem;
use crate::character_sets::StudyKind;
use crate::courses::CharacterRegionPage;

pub fn character_set(
    region: usize,
    page: usize,
    data: &CharacterRegionPage,
) -> Option<CharacterStudySet> {
    if data.characters.is_empty() {
        return None;
    }
    Some(CharacterStudySet {
        id: format!("character-{region}-{page}"),
        title: format!("Characters {} / page {}", region + 1, page + 1),
        kind: StudyKind::Character,
        items: data
            .characters
            .iter()
            .map(|item| StudyItem {
                identity: item.character.clone(),
                glyph: item.character.clone(),
                answer: format!(
                    "{} · Radical {} · {} strokes · U+{:X}",
                    item.pinyin.as_deref().unwrap_or("Reading unavailable"),
                    item.radical_number
                        .map_or("unknown".to_owned(), |number| number.to_string()),
                    item.stroke_count
                        .map_or("unknown".to_owned(), |count| count.to_string()),
                    item.unicode_scalar
                ),
            })
            .collect(),
    })
}

pub fn radical_set(region: usize, data: &CharacterRegionPage) -> Option<CharacterStudySet> {
    if data.radicals.is_empty() {
        return None;
    }
    Some(CharacterStudySet {
        id: format!("radical-{region}"),
        title: format!("Radicals in collection {}", region + 1),
        kind: StudyKind::Radical,
        items: data
            .radicals
            .iter()
            .map(|radical| StudyItem {
                identity: radical.radical_number.to_string(),
                glyph: radical.radical_glyph.clone(),
                answer: format!("Kangxi radical {}", radical.radical_number),
            })
            .collect(),
    })
}
