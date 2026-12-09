use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HanziAnimationSpeed {
    Slow,
    #[default]
    Normal,
    Fast,
    VeryFast,
}

impl HanziAnimationSpeed {
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Slow, "Slow"),
        (Self::Normal, "Normal"),
        (Self::Fast, "Fast"),
        (Self::VeryFast, "Very fast"),
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Slow => "slow",
            Self::Normal => "normal",
            Self::Fast => "fast",
            Self::VeryFast => "very_fast",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(speed, _)| speed.key() == key)
            .map(|(speed, _)| *speed)
    }

    pub const fn stroke_interval_ms(self) -> usize {
        match self {
            Self::Slow => 1200,
            Self::Normal => 850,
            Self::Fast => 600,
            Self::VeryFast => 425,
        }
    }

    pub const fn reveal_duration_ms(self) -> usize {
        match self {
            Self::Slow => 1059,
            Self::Normal => 750,
            Self::Fast => 529,
            Self::VeryFast => 375,
        }
    }

    pub const fn direction_duration_ms(self) -> usize {
        self.stroke_interval_ms() * 2
    }

    pub const fn pulse_duration_ms(self) -> usize {
        self.stroke_interval_ms() * 1500 / 850
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExerciseHanziSize {
    Small,
    #[default]
    Normal,
    Large,
    ExtraLarge,
}

impl ExerciseHanziSize {
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Small, "Small"),
        (Self::Normal, "Normal"),
        (Self::Large, "Large"),
        (Self::ExtraLarge, "Extra large"),
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExerciseHanziSpacing {
    #[default]
    Normal,
    Relaxed,
    Wide,
    ExtraWide,
}

impl ExerciseHanziSpacing {
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Normal, "Normal"),
        (Self::Relaxed, "Relaxed"),
        (Self::Wide, "Wide"),
        (Self::ExtraWide, "Extra wide"),
    ];
}
