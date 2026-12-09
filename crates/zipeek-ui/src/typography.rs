#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Typography {
    PageTitle,
    PageTitleCompact,
    SectionTitle,
    Subheading,
    Heading,
    SmallHeading,
    BodyMuted,
    Caption,
    RelaxedMuted,
    Metric,
    SmallMetric,
}

impl Typography {
    pub const fn class(self) -> &'static str {
        match self {
            Self::PageTitle => "text-3xl font-bold",
            Self::PageTitleCompact => "text-2xl font-bold",
            Self::SectionTitle => "text-lg font-semibold",
            Self::Subheading => "text-xl font-semibold",
            Self::Heading => "font-semibold",
            Self::SmallHeading => "text-sm font-semibold",
            Self::BodyMuted => "text-sm text-muted",
            Self::Caption => "text-xs text-muted",
            Self::RelaxedMuted => "text-sm leading-relaxed text-muted",
            Self::Metric => "text-xl font-semibold tabular-nums",
            Self::SmallMetric => "text-lg font-semibold tabular-nums",
        }
    }
}
