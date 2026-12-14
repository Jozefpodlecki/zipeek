mod metadata;
#[cfg(test)]
mod tests;
pub use metadata::{DocumentationSection, DocumentStatus, DocumentMetadata, document_metadata, display_name};

use std::collections::BTreeMap;
use crate::DocumentEntry;

pub type DocumentGroups = BTreeMap<String, BTreeMap<String, Vec<DocumentEntry>>>;

pub fn category(path: &str) -> String {
    document_metadata(path).section.label().to_owned()
}

pub fn topic(path: &str) -> String {
    document_metadata(path).topic
}

pub fn visible(entry: &DocumentEntry) -> bool {
    entry.markdown && document_metadata(&entry.path).status != DocumentStatus::Internal
}

pub fn matches_search(entry: &DocumentEntry, search: &str) -> bool {
    let search = search.trim().to_lowercase();
    search.is_empty()
        || entry.title.to_lowercase().contains(&search)
        || entry.path.to_lowercase().contains(&search)
}

fn search_rank(entry: &DocumentEntry, search: &str) -> u8 {
    if search.is_empty() {
        return 0;
    }
    let name = entry.title.to_lowercase();
    if name == search {
        0
    } else if name.starts_with(search) {
        1
    } else if name.contains(search) {
        2
    } else if entry.path.to_lowercase().contains(search) {
        3
    } else {
        4
    }
}

pub fn rank_search_entries(
    entries: &[DocumentEntry],
    query: &str,
    scores: &BTreeMap<String, u32>,
) -> Vec<DocumentEntry> {
    let query = query.trim().to_lowercase();
    let mut results: Vec<_> = entries
        .iter()
        .filter(|entry| {
            visible(entry) && (matches_search(entry, &query) || scores.contains_key(&entry.path))
        })
        .cloned()
        .collect();
    results.sort_by(|a, b| {
        search_rank(a, &query)
            .cmp(&search_rank(b, &query))
            .then_with(|| scores.get(&b.path).cmp(&scores.get(&a.path)))
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.path.cmp(&b.path))
    });
    results
}

pub fn group_entries(entries: &[DocumentEntry]) -> DocumentGroups {
    let mut groups = DocumentGroups::new();
    for entry in entries.iter().filter(|entry| visible(entry)) {
        let metadata = document_metadata(&entry.path);
        groups
            .entry(metadata.section.label().to_owned())
            .or_default()
            .entry(metadata.topic)
            .or_default()
            .push(entry.clone());
    }
    for topics in groups.values_mut() {
        for documents in topics.values_mut() {
            documents.sort_by(|a, b| {
                document_metadata(&a.path)
                    .order
                    .cmp(&document_metadata(&b.path).order)
                    .then_with(|| a.title.cmp(&b.title))
                    .then_with(|| a.path.cmp(&b.path))
            });
        }
    }
    groups
}

pub fn ordered_categories(groups: &DocumentGroups) -> Vec<&String> {
    let mut names: Vec<_> = groups.keys().collect();
    names.sort_by_key(|name| {
        DocumentationSection::ORDER
            .iter()
            .position(|section| section.label() == name.as_str())
            .unwrap_or(usize::MAX)
    });
    names
}

pub fn ordered_topics<T>(topics: &BTreeMap<String, T>) -> Vec<(&String, &T)> {
    let mut entries: Vec<_> = topics.iter().collect();
    entries.sort_by(|(a, _), (b, _)| topic_order(a).cmp(&topic_order(b)).then_with(|| a.cmp(b)));
    entries
}

fn topic_order(topic: &str) -> u8 {
    if topic == "Overview" { 0 } else { 1 }
}

pub fn reading_neighbours<'a>(
    entries: &'a [DocumentEntry],
    current: &str,
) -> (Option<&'a DocumentEntry>, Option<&'a DocumentEntry>) {
    let mut order = entries
        .iter()
        .filter(|entry| entry.markdown && visible(entry))
        .collect::<Vec<_>>();
    order.sort_by(|a, b| {
        let ma = document_metadata(&a.path);
        let mb = document_metadata(&b.path);
        let rank = |section: DocumentationSection| {
            DocumentationSection::ORDER
                .iter()
                .position(|value| *value == section)
                .unwrap_or(usize::MAX)
        };
        rank(ma.section)
            .cmp(&rank(mb.section))
            .then_with(|| topic_order(&ma.topic).cmp(&topic_order(&mb.topic)))
            .then_with(|| ma.topic.cmp(&mb.topic))
            .then_with(|| ma.order.cmp(&mb.order))
            .then_with(|| a.title.cmp(&b.title))
    });
    let Some(index) = order.iter().position(|entry| entry.path == current) else {
        return (None, None);
    };
    (
        index.checked_sub(1).and_then(|i| order.get(i)).copied(),
        order.get(index + 1).copied(),
    )
}
