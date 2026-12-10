use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListeningHintVisibility {
    Never,
    #[default]
    AfterAnswer,
    Always,
}

impl ListeningHintVisibility {
    pub fn visible(self, answered: bool) -> bool {
        matches!(self, Self::Always) || (answered && matches!(self, Self::AfterAnswer))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListeningChoiceOptions {
    pub pinyin: ListeningHintVisibility,
    pub meaning: ListeningHintVisibility,
    pub autoplay: bool,
}

