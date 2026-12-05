use std::collections::BTreeSet;

use super::Candidate;
use super::compatibility::compatible;

pub fn shuffle<T>(items: &mut [T], mut seed: u64) {
    seed |= 1;
    for index in (1..items.len()).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        items.swap(index, (seed % (index as u64 + 1)) as usize);
    }
}

pub fn choose_words(pool: &[Candidate], count: usize, seed: u64) -> Option<Vec<Candidate>> {
    if count == 0
        || pool
            .iter()
            .map(|word| word.association.icon_key)
            .collect::<BTreeSet<_>>()
            .len()
            < count
        || pool
            .iter()
            .map(|word| word.association.hanzi)
            .collect::<BTreeSet<_>>()
            .len()
            < count
    {
        return None;
    }
    for attempt in 0..32_u64 {
        let mut order: Vec<_> = pool.iter().collect();
        shuffle(
            &mut order,
            seed.wrapping_add(attempt.wrapping_mul(0x9e37_79b9_7f4a_7c15)),
        );
        let mut selected = Vec::<Candidate>::new();
        for candidate in order {
            if selected.iter().all(|other| compatible(other, candidate)) {
                selected.push((*candidate).clone());
                if selected.len() == count {
                    return Some(selected);
                }
            }
        }
    }
    None
}

pub fn supports(pool: &[Candidate], count: usize) -> bool {
    choose_words(pool, count, 17).is_some()
}


fn fill_review(
    selected: &mut Vec<Candidate>,
    pool: &[Candidate],
    count: usize,
    seed: u64,
) {
    let mut order: Vec<_> = pool.iter().collect();
    shuffle(&mut order, seed);
    for candidate in order {
        if selected.len() == count {
            break;
        }
        if selected.iter().all(|other| compatible(other, candidate)) {
            selected.push((*candidate).clone());
        }
    }
}

pub fn choose_review_words(
    targets: &[Candidate],
    pool: &[Candidate],
    previous: &[Candidate],
    count: usize,
    seed: u64,
) -> Option<Vec<Candidate>> {
    if targets.is_empty() || targets.len() > count {
        return None;
    }
    let mut selected = targets.to_vec();
    fill_review(&mut selected, pool, count, seed);
    if selected.len() != count {
        selected = targets.to_vec();
        fill_review(&mut selected, previous, count, seed);
    }
    if selected.len() != count {
        return None;
    }
    shuffle(&mut selected, seed.wrapping_add(0x9e37_79b9));
    Some(selected)
}
