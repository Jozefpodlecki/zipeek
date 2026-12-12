#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Existing,
    Primary,
    Secondary,
    Destructive,
    CompactPrimary,
    CompactSecondary,
    Outline,
    CompactOutline,
    RaisedIcon,
    PaddedOutline,
    SmallOutline,
    PaddedCompactOutline,
    TextAction,
    MenuAction,
    IconOutline,
    CompactIconOutline,
    IconPrimary,
    SearchAction,
    RecoveryBack,
    RecoveryRetry,
    ModalSecondary,
    ModalDestructive,
}

impl ButtonVariant {
    pub const fn class(self) -> &'static str {
        match self {
            Self::Existing => "",
            Self::RecoveryBack => {
                "inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            }
            Self::RecoveryRetry => {
                "inline-flex size-11 items-center justify-center rounded-lg border border-line bg-raised text-ink hover:bg-surface focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            }
            Self::ModalSecondary => {
                "inline-flex size-10 items-center justify-center rounded-lg border border-line hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
            }
            Self::ModalDestructive => {
                "inline-flex size-10 items-center justify-center rounded-lg bg-red-700 text-white hover:bg-red-800 focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
            }
            Self::PaddedOutline => "rounded-lg border border-line px-4 py-3",
            Self::SmallOutline => "rounded-lg border border-line px-3 py-2 text-sm",
            Self::PaddedCompactOutline => "rounded-lg border border-line px-3 py-2",
            Self::TextAction => "rounded-md px-2 py-1 text-sm text-accent hover:bg-raised",
            Self::MenuAction => {
                "flex items-center gap-2 rounded-md px-2 py-2 text-left hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent"
            }
            Self::CompactIconOutline => {
                "grid size-9 shrink-0 place-items-center rounded-lg border border-line hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent"
            }
            Self::IconOutline => {
                "grid size-11 place-items-center rounded-lg border border-line hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
            }
            Self::IconPrimary => {
                "grid size-11 place-items-center rounded-lg bg-brand-action text-white focus-visible:outline-2 focus-visible:outline-accent"
            }
            Self::SearchAction => {
                "grid size-8 shrink-0 place-items-center rounded-md text-muted hover:bg-surface hover:text-ink focus-visible:outline-2 focus-visible:outline-accent"
            }
            Self::Primary => {
                "rounded-lg bg-brand-action text-white hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
            }
            Self::Secondary => {
                "rounded-lg border border-line hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
            }
            Self::CompactPrimary => {
                "rounded-lg bg-brand-action px-3 py-2 text-sm text-white disabled:opacity-50"
            }
            Self::CompactSecondary => {
                "rounded-lg border border-line px-3 py-2 text-sm hover:bg-raised disabled:opacity-50"
            }
            Self::Outline => "rounded-lg border border-line px-4 py-2",
            Self::CompactOutline => {
                "rounded-lg border border-line px-3 py-2 text-sm disabled:opacity-50"
            }
            Self::RaisedIcon => {
                "inline-flex size-11 items-center justify-center rounded-lg border border-line bg-raised text-ink transition-colors hover:bg-surface focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-action disabled:opacity-40"
            }
            Self::Destructive => {
                "rounded-lg bg-red-700 text-white hover:bg-red-800 focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
            }
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonKind {
    #[default]
    Button,
    Submit,
}

impl ButtonKind {
    pub(super) const fn native_type(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Submit => "submit",
        }
    }
}
