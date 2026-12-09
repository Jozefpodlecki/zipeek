#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GridStyle {
    TwoColumns,
    ThreeColumns,
    CompactTwoColumns,
    CompactThreeColumns,
    Catalogue,
    WideCatalogue,
}

impl GridStyle {
    pub const fn class(self) -> &'static str {
        match self {
            Self::TwoColumns => "grid gap-3 sm:grid-cols-2",
            Self::ThreeColumns => "grid gap-3 sm:grid-cols-3",
            Self::CompactTwoColumns => "grid gap-2 sm:grid-cols-2",
            Self::CompactThreeColumns => "grid gap-2 sm:grid-cols-3",
            Self::Catalogue => "grid gap-2 sm:grid-cols-2 lg:grid-cols-3",
            Self::WideCatalogue => "grid gap-2 sm:grid-cols-2 xl:grid-cols-3",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PanelStyle {
    Standard,
    Surface,
    Compact,
}

impl PanelStyle {
    pub const fn class(self) -> &'static str {
        match self {
            Self::Standard => "space-y-3 rounded-xl border border-line p-4",
            Self::Surface => "space-y-3 rounded-xl border border-line bg-surface p-4",
            Self::Compact => "space-y-2 rounded-lg border border-line p-3",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FlowStyle {
    ActionRow,
    WrappingRow,
}

impl FlowStyle {
    pub const fn class(self) -> &'static str {
        match self {
            Self::ActionRow => "flex flex-wrap items-center gap-2",
            Self::WrappingRow => "flex flex-wrap gap-2",
        }
    }
}
