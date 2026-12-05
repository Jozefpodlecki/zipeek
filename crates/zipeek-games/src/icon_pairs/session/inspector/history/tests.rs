use super::*;
use crate::icon_pairs::config::Source;
use crate::icon_pairs::round::candidates;

fn entries(start: usize, end: usize) -> Vec<HistoryEntry> {
    let candidate = candidates(&[], Source::Curated).into_iter().next().unwrap();
    (start..end)
        .map(|index| HistoryEntry {
            candidate: candidate.clone(),
            outcome: match index % 3 {
                0 => Outcome::Matched,
                1 => Outcome::Assisted,
                _ => Outcome::Failed,
            },
            mistakes: index,
        })
        .collect()
}

fn indices(page: &HistoryPage<'_>) -> Vec<usize> {
    page.entries.iter().map(|entry| entry.mistakes).collect()
}

#[test]
fn history_pages_are_bounded_and_newest_first_across_rounds() {
    let previous = entries(0, 19);
    let current = entries(19, 24);
    let query = HistoryQuery::default();
    let first = query.project(&current, &previous);
    assert_eq!(indices(&first), (14..24).rev().collect::<Vec<_>>());
    assert!(!first.has_previous && first.has_next);
    let second = query.next().project(&current, &previous);
    assert_eq!(indices(&second), (4..14).rev().collect::<Vec<_>>());
    assert!(second.has_previous && second.has_next);
    let third = query.next().next().project(&current, &previous);
    assert_eq!(indices(&third), (0..4).rev().collect::<Vec<_>>());
    assert!(third.has_previous && !third.has_next);
}

#[test]
fn filtering_resets_page_and_never_includes_other_outcomes() {
    let previous = entries(0, 33);
    let current = entries(33, 36);
    let query = HistoryQuery::default()
        .next()
        .filtered(HistoryFilter::Outcome(Outcome::Failed));
    let first = query.project(&current, &previous);
    assert_eq!(indices(&first), vec![35, 32, 29, 26, 23, 20, 17, 14, 11, 8]);
    assert!(!first.has_previous && first.has_next);
    let second = query.next().project(&current, &previous);
    assert_eq!(indices(&second), vec![5, 2]);
    assert!(!second.has_next);
    assert_eq!(query.next().previous().page, 0);
    let empty = query.project(&[], &[]);
    assert!(empty.entries.is_empty());
    assert!(!empty.has_previous && !empty.has_next);
}
