use super::CatalogueRadical;
use zipeek_pedagogy::learning::study_sets::{CharacterStudySet, StudyItem, StudyKind};

pub(super) fn study_sets(
    seed: u64,
    hanzi: &[String],
    radical_items: &[CatalogueRadical],
) -> Vec<CharacterStudySet> {
    let characters = hanzi
        .iter()
        .map(|character| StudyItem {
            identity: character.clone(),
            glyph: character.clone(),
            answer: format!("Character {character}"),
        })
        .collect::<Vec<_>>();
    let radicals = radical_items
        .iter()
        .map(|radical| StudyItem {
            identity: radical.radical_number.to_string(),
            glyph: radical.radical_glyph.clone(),
            answer: format!("Radical {}", radical.radical_number),
        })
        .collect::<Vec<_>>();
    [
        (StudyKind::Character, characters),
        (StudyKind::Radical, radicals),
    ]
    .into_iter()
    .flat_map(|(kind, items)| {
        items
            .chunks(100)
            .enumerate()
            .map(|(index, items)| CharacterStudySet {
                id: format!(
                    "sim-{seed:016x}-{}-{index}",
                    if kind == StudyKind::Character {
                        "characters"
                    } else {
                        "radicals"
                    }
                ),
                title: format!(
                    "{} study set {}",
                    if kind == StudyKind::Character {
                        "Character"
                    } else {
                        "Radical"
                    },
                    index + 1
                ),
                kind,
                items: items.to_vec(),
            })
            .collect::<Vec<_>>()
    })
    .collect()
}
