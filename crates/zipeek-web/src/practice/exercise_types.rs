use zipeek_core::practice::ParsedPracticeQuery;

use std::collections::{BTreeMap, HashMap};
use yew_router::prelude::Location;
use zipeek_core::practice::{ExerciseVariant, NormalizedPracticeQuery};

pub(super) const EXERCISES: [ExerciseVariant; ExerciseVariant::CANONICAL.len()] =
    ExerciseVariant::CANONICAL;

pub(crate) fn canonical(types: &[ExerciseVariant]) -> Vec<ExerciseVariant> {
    EXERCISES
        .into_iter()
        .filter(|variant| types.contains(variant))
        .collect()
}

pub(crate) fn read_types(
    location: Option<&Location>,
    current: ExerciseVariant,
) -> Vec<ExerciseVariant> {
    let raw = location
        .and_then(|location| location.query::<HashMap<String, String>>().ok())
        .and_then(|query| query.get("types").cloned());
    parse_types(raw.as_deref(), current)
}

fn parse_types(raw: Option<&str>, current: ExerciseVariant) -> Vec<ExerciseVariant> {
    let Some(raw) = raw else { return vec![current] };
    let selected = raw
        .split(',')
        .filter_map(|token| ExerciseVariant::from_seed_token(token.trim()))
        .collect::<Vec<_>>();
    let types = canonical(&selected);
    if types.contains(&current) {
        types
    } else {
        log::warn!("Practice types must include the current route; using this type only");
        vec![current]
    }
}

pub(crate) fn query_pairs(
    query: &NormalizedPracticeQuery,
    types: &[ExerciseVariant],
) -> BTreeMap<String, String> {
    let mut pairs = query.query_pairs().into_iter().collect::<BTreeMap<_, _>>();
    let types = canonical(types);
    if types.len() > 1 {
        pairs.insert(
            "types".into(),
            types
                .iter()
                .map(|variant| variant.seed_token())
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    pairs
}

pub(crate) fn choose(
    types: &[ExerciseVariant],
    previous: Option<ExerciseVariant>,
    sample: u64,
) -> Option<ExerciseVariant> {
    let candidates = types
        .iter()
        .copied()
        .filter(|variant| types.len() == 1 || Some(*variant) != previous)
        .collect::<Vec<_>>();
    candidates
        .get((sample % candidates.len().max(1) as u64) as usize)
        .copied()
}

pub(crate) fn random_type(
    types: &[ExerciseVariant],
    previous: Option<ExerciseVariant>,
) -> Result<ExerciseVariant, String> {
    let sample = if types.len() > 1 {
        let mut bytes = [0u8; 8];
        getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
        u64::from_le_bytes(bytes)
    } else {
        0
    };
    choose(types, previous, sample).ok_or_else(|| "Choose at least one exercise type".to_owned())
}

