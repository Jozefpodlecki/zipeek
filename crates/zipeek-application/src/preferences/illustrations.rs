use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct IllustrationPreferences {
    pub enabled: bool,
    pub frequency: u8,
    pub prefetch: bool,
}

impl Default for IllustrationPreferences {
    fn default() -> Self {
        Self {
            enabled: false,
            frequency: 50,
            prefetch: true,
        }
    }
}

impl IllustrationPreferences {
    pub fn frequency(self) -> u8 {
        self.frequency.min(100)
    }
}
