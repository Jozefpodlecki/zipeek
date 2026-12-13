#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PracticeStep {
    #[default]
    Path,
    Exercises,
    Material,
    Summary,
}

impl PracticeStep {
    pub const ALL: [Self; 4] = [Self::Path, Self::Exercises, Self::Material, Self::Summary];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Path => "path",
            Self::Exercises => "exercises",
            Self::Material => "vocabulary",
            Self::Summary => "summary",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Path => "Path",
            Self::Exercises => "Exercises",
            Self::Material => "Material",
            Self::Summary => "Summary",
        }
    }

    pub const fn guidance(self) -> &'static str {
        match self {
            Self::Path => "Choose Quick or Advanced Practice.",
            Self::Exercises => "Choose exercises, then continue. Configuration is optional.",
            Self::Material => "Choose vocabulary, sentence sets and grammar patterns needed by the selected exercises.",
            Self::Summary => "Review your selections and start practice.",
        }
    }

    pub const fn index(self) -> usize {
        match self {
            Self::Path => 0,
            Self::Exercises => 1,
            Self::Material => 2,
            Self::Summary => 3,
        }
    }

    pub const fn is_before(self, current: Self) -> bool {
        self.index() < current.index()
    }

    pub fn previous(self) -> Option<Self> {
        self.index().checked_sub(1).map(|index| Self::ALL[index])
    }

    pub fn next(self) -> Option<Self> {
        Self::ALL.get(self.index() + 1).copied()
    }
}
