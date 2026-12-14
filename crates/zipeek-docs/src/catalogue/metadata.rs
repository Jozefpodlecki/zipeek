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
    pub const ORDER: [Self; 11] = [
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
    let area = path.split('/').nth(1).unwrap_or("");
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
            DocumentationSection::ProductUx => match area {
                "foundation" => "Foundation".into(),
                "practice" => "Practice interface".into(),
                "pages" => "Pages".into(),
                "references" => "Visual references".into(),
                _ => "Overview".into(),
            },
            DocumentationSection::DictionaryData => match area {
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
            DocumentationSection::LearningPractice => match area {
                "hanzi" => "Hanzi writing".into(),
                "pedagogy" => "Pedagogy".into(),
                "courses" => "Courses".into(),
                "translation" => "Sentences".into(),
                "practice" => "Practice".into(),
                _ => "Overview".into(),
            },
            DocumentationSection::Games => "Game systems".into(),
            DocumentationSection::TestingQuality => match area {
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

