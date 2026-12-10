use std::collections::BTreeMap;

use zipeek_docs::{DocumentEntry, DocumentHeading};

pub type DocumentGroups = BTreeMap<String, BTreeMap<String, Vec<DocumentEntry>>>;

#[derive(Clone, PartialEq, Eq)]
pub struct DocumentToc {
    pub path: String,
    pub headings: Vec<DocumentHeading>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentationSection {
    GettingStarted,
    ProductUx,
    LearningPractice,
    Games,
    DictionaryData,
    Architecture,
    Engineering,
    TestingQuality,
    BuildDeployment,
    ProjectManagement,
    Issues,
}

impl DocumentationSection {
    const ORDER: [Self; 11] = [
        Self::GettingStarted,
        Self::ProductUx,
        Self::LearningPractice,
        Self::Games,
        Self::DictionaryData,
        Self::Architecture,
        Self::Engineering,
        Self::TestingQuality,
        Self::BuildDeployment,
        Self::ProjectManagement,
        Self::Issues,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::GettingStarted => "Getting started",
            Self::ProductUx => "Product & UX",
            Self::LearningPractice => "Learning & Practice",
            Self::Games => "Games",
            Self::DictionaryData => "Dictionary & Data",
            Self::Architecture => "Architecture",
            Self::Engineering => "Engineering",
            Self::TestingQuality => "Testing & Quality",
            Self::BuildDeployment => "Build & Deployment",
            Self::ProjectManagement => "Project Management",
            Self::Issues => "Issues",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentStatus {
    Maintained,
    Internal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentMetadata {
    pub section: DocumentationSection,
    pub topic: String,
    pub status: DocumentStatus,
    pub order: u16,
}

pub fn display_name(value: &str) -> String {
    value
        .split(['-', '_', ' '])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                format!("{}{}", first.to_uppercase(), chars.as_str())
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn document_metadata(path: &str) -> DocumentMetadata {
    let name = path.rsplit('/').next().unwrap_or(path);
    let status = DocumentStatus::Maintained;
    let section = if path == "README.md" || path.starts_with("getting-started/") {
        DocumentationSection::GettingStarted
    } else if path.starts_with("product-ux/") {
        DocumentationSection::ProductUx
    } else if path.starts_with("learning-practice/") {
        DocumentationSection::LearningPractice
    } else if path.starts_with("games/") {
        DocumentationSection::Games
    } else if path == "DATASET_REFINEMENT.md" || path.starts_with("dictionary-data/") {
        DocumentationSection::DictionaryData
    } else if path.starts_with("architecture/") {
        DocumentationSection::Architecture
    } else if path.starts_with("engineering/") {
        DocumentationSection::Engineering
    } else if path.starts_with("testing-quality/") {
        DocumentationSection::TestingQuality
    } else if path.starts_with("build-deployment/") {
        DocumentationSection::BuildDeployment
    } else if path == "future.md" || path.starts_with("project-management/") {
        DocumentationSection::ProjectManagement
    } else if path.starts_with("issues/") {
        DocumentationSection::Issues
    } else {
        DocumentationSection::GettingStarted
    };
    let topic = if name == "README.md" && path.matches('/').count() <= 1 {
        "Overview".into()
    } else if path == "DATASET_REFINEMENT.md" {
        "Editorial workflow".into()
    } else if path == "future.md" {
        "Future proposals".into()
    } else {
        match section {
            DocumentationSection::GettingStarted => {
                if path == "getting-started/local-development.md" {
                    "Local development".into()
                } else {
                    "Overview".into()
                }
            }
            DocumentationSection::Issues => {
                let area = path
                    .strip_prefix("issues/")
                    .unwrap_or(path)
                    .split('/')
                    .next()
                    .unwrap_or("");
                match area {
                    "README.md" | "OPEN.md" | "ORIGINAL_REPORT_2026-11-17.md" => {
                        "Index & provenance".into()
                    }
                    "onboarding" => "Onboarding".into(),
                    "practice" => "Practice".into(),
                    "vocabulary" => "Vocabulary".into(),
                    "courses" => "Courses".into(),
                    "games" => "Games".into(),
                    "sentences" => "Sentences".into(),
                    "translation" => "Translation".into(),
                    _ => "Other".into(),
                }
            }
            DocumentationSection::ProductUx => match path.split('/').nth(1).unwrap_or("") {
                "foundation" => "Foundation".into(),
                "practice" => "Practice interface".into(),
                "pages" => "Pages".into(),
                "references" => "Visual references".into(),
                _ => "Overview".into(),
            },
            DocumentationSection::DictionaryData => match path.split('/').nth(1).unwrap_or("") {
                "schema" => "Database".into(),
                "personal" => "Personal storage".into(),
                "vocabulary" => "Vocabulary".into(),
                _ => "Dictionary".into(),
            },
            DocumentationSection::Architecture => {
                if path == "architecture/crate-responsibilities.md" {
                    "Crate ownership".into()
                } else if path.starts_with("architecture/modules/") {
                    "Components".into()
                } else {
                    "System".into()
                }
            }
            DocumentationSection::Engineering => "Development".into(),
            DocumentationSection::LearningPractice => match path.split('/').nth(1).unwrap_or("") {
                "hanzi" => "Hanzi writing".into(),
                "pedagogy" => "Pedagogy".into(),
                "courses" => "Courses".into(),
                "translation" => "Sentences".into(),
                "practice" => "Practice".into(),
                _ => "Overview".into(),
            },
            DocumentationSection::Games => "Game systems".into(),
            DocumentationSection::TestingQuality => match path.split('/').nth(1).unwrap_or("") {
                "e2e" => "E2E and evidence".into(),
                "acceptance" => "Acceptance and quality".into(),
                _ => "Verification".into(),
            },
            DocumentationSection::BuildDeployment => {
                if path == "build-deployment/commands.md" {
                    "Command reference".into()
                } else if path.starts_with("build-deployment/services/") {
                    "Services".into()
                } else {
                    "Build and release".into()
                }
            }
            DocumentationSection::ProjectManagement => {
                if path.starts_with("project-management/decisions/") {
                    "Decisions".into()
                } else if path.starts_with("project-management/plans/") {
                    "Plans".into()
                } else {
                    "Current work".into()
                }
            }
        }
    };
    let order = match name {
        "README.md" => 0,
        "OPEN.md" => 1,
        "ORIGINAL_REPORT_2026-11-17.md" => 200,
        "product.md" => 10,
        "ux.md" => 20,
        "architecture.md" => 10,
        "ui-architecture.md" => 20,
        "db.md" => 10,
        "testing.md" => 10,
        "current.md" => 10,
        "documentation-quality.md" => 20,
        "user-reported-issues.md" => 25,
        "release-naming.md" => 10,
        _ => 100,
    };
    DocumentMetadata {
        section,
        topic,
        status,
        order,
    }
}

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
