#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum FieldStyle {
    #[default]
    Existing,
    RaisedPadded,
    RaisedCompact,
    RaisedBlock,
    RaisedBlockInk,
    SearchInline,
    RaisedSelect,
    RaisedSmall,
}

impl FieldStyle {
    pub(super) const fn class(self) -> &'static str {
        match self {
            Self::Existing => "",
            Self::RaisedPadded => "w-full rounded-lg border border-line bg-raised p-3",
            Self::RaisedCompact => "w-full rounded-lg border border-line bg-raised p-2",
            Self::RaisedBlock => "block w-full rounded-lg border border-line bg-raised px-3 py-2",
            Self::RaisedBlockInk => {
                "block w-full rounded-lg border border-line bg-raised px-3 py-2 text-ink"
            }
            Self::SearchInline => "min-h-11 min-w-0 flex-1 bg-transparent text-sm outline-none",
            Self::RaisedSelect => "min-h-11 rounded-lg border border-line bg-raised px-3",
            Self::RaisedSmall => "rounded-lg border border-line bg-raised p-2",
        }
    }
}
