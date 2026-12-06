use yew_icons::IconData;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssociationKind {
    Direct,
    Conceptual,
}

pub(super) struct MappedWord {
    pub hanzi: &'static str,
    pub pinyin: &'static str,
    pub gloss: &'static str,
    pub kind: AssociationKind,
}

pub(super) struct IconAssociation {
    pub key: &'static str,
    pub icon: IconData,
    pub words: &'static [MappedWord],
}

#[derive(Clone, Copy, PartialEq)]
pub struct IconWord {
    pub icon: IconData,
    pub icon_key: &'static str,
    pub hanzi: &'static str,
    pub pinyin: &'static str,
    pub gloss: &'static str,
    pub kind: AssociationKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogueStats {
    pub registered_icons: usize,
    pub unmapped_icons: usize,
    pub icons: usize,
    pub words: usize,
    pub associations: usize,
    pub direct: usize,
    pub conceptual: usize,
}
