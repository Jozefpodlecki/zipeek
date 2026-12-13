use crate::app::Route;
use yew_icons::IconData;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudioMode {
    Write,
    Recognize,
}

impl StudioMode {
    pub const ALL: [Self; 2] = [Self::Write, Self::Recognize];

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

    pub const fn route(self) -> Route {
        match self {
            Self::Write => Route::HanziStudio,
            Self::Recognize => Route::HanziStudioRecognition,
        }
    }
}
