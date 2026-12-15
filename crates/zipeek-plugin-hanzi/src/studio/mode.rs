use yew_icons::IconData;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudioMode {
    Write,
    Recognize,
}

impl StudioMode {
    pub const ALL: [Self; 2] = [Self::Write, Self::Recognize];
    pub const WORD_ID_QUERY: &'static str = "word_id";

    pub const fn key(self) -> &'static str {
        match self {
            Self::Write => "write",
            Self::Recognize => "recognize",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Write => "Write Hanzi",
            Self::Recognize => "Recognize Hanzi",
        }
    }

    pub const fn icon(self) -> IconData {
        match self {
            Self::Write => IconData::LUCIDE_PENCIL,
            Self::Recognize => IconData::LUCIDE_SCAN_LINE,
        }
    }

    pub const fn path(self) -> &'static str {
        match self {
            Self::Write => "/hanzi-studio",
            Self::Recognize => "/hanzi-studio/recognize",
        }
    }

    pub fn href(self) -> String {
        format!("#{}", self.path())
    }

    pub fn writing_href(word_id: i32) -> String {
        format!("#{}?{}={word_id}", Self::Write.path(), Self::WORD_ID_QUERY)
    }
}
