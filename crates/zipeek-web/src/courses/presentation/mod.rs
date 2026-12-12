mod practice_action;
mod summary;

pub use practice_action::MaterialPracticeAction;
pub use summary::MaterialSetSummary;

use yew_icons::IconData;
use zipeek_core::material::AcquisitionKind;

pub struct MaterialPresentation {
    pub icon: IconData,
    pub singular: &'static str,
    pub collection: &'static str,
    pub units: &'static str,
}

impl MaterialPresentation {
    pub fn for_kind(kind: AcquisitionKind) -> Self {
        let (icon, singular, collection, units) = match kind {
            AcquisitionKind::Vocabulary => {
                (IconData::LUCIDE_BOOK_OPEN, "Word set", "word sets", "words")
            }
            AcquisitionKind::Character => (
                IconData::LUCIDE_PENCIL,
                "Hanzi set",
                "Hanzi sets",
                "characters",
            ),
            AcquisitionKind::Grammar => (
                IconData::LUCIDE_FILE_TEXT,
                "Grammar set",
                "grammar sets",
                "patterns",
            ),
            AcquisitionKind::Radical => (
                IconData::LUCIDE_PUZZLE,
                "Radical set",
                "radical sets",
                "radicals",
            ),
            AcquisitionKind::Pinyin => (
                IconData::LUCIDE_VOLUME_2,
                "Pinyin set",
                "Pinyin sets",
                "items",
            ),
        };
        Self {
            icon,
            singular,
            collection,
            units,
        }
    }
}

pub const MATERIAL_ACTION_CLASSES: &str = "grid size-9 shrink-0 place-items-center rounded-lg border border-line text-accent cursor-theme-pointer hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:cursor-theme-disabled disabled:opacity-50";
