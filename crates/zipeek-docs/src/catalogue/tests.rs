use super::*;

fn entry(path: &str, title: &str) -> DocumentEntry {
    DocumentEntry { path: path.into(), title: title.into(), markdown: true }
}

#[test]
fn categories_topics_and_reading_order_are_consistent() {
    let entries = vec![
        entry("architecture/modules/example.md", "Example"),
        entry("architecture/README.md", "Architecture"),
        entry("getting-started/README.md", "Start"),
        entry("architecture/architecture.md", "System"),
    ];
    let groups = group_entries(&entries);
    assert_eq!(ordered_categories(&groups), ["Getting started", "Architecture"]);
    assert_eq!(document_metadata(&entries[0].path).topic, "Components");
    assert_eq!(ordered_topics(&groups["Architecture"])[0].0, "Overview");
    let (previous, next) = reading_neighbours(&entries, "architecture/README.md");
    assert_eq!(previous.unwrap().path, "getting-started/README.md");
    assert_eq!(next.unwrap().path, "architecture/modules/example.md");
    assert_eq!(reading_neighbours(&entries, "absent.md"), (None, None));
}

#[test]
fn search_prioritizes_exact_prefix_substring_then_index_matches() {
    let mut hidden = entry("architecture/hidden.pdf", "Practice");
    hidden.markdown = false;
    let entries = vec![
        entry("architecture/other.md", "Exercises"),
        entry("architecture/x.md", "Practice setup"),
        entry("architecture/y.md", "Daily Practice"),
        entry("architecture/z.md", "Practice"),
        hidden,
    ];
    let scores = BTreeMap::from([("architecture/other.md".into(), 1000)]);
    let ranked = rank_search_entries(&entries, " Practice ", &scores);
    assert_eq!(ranked.iter().map(|entry| entry.title.as_str()).collect::<Vec<_>>(),
        ["Practice", "Practice setup", "Daily Practice", "Exercises"]);
}
