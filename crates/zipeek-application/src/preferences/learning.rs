use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use zipeek_exercises::practice_draft::HskBand;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HskPreferences {
    pub standard: u8,
    pub bands: Vec<(u8, u8)>,
}

impl Default for HskPreferences {
    fn default() -> Self {
        Self {
            standard: 3,
            bands: vec![(3, 1)],
        }
    }
}

impl HskPreferences {
    pub fn selected_bands(&self) -> BTreeSet<HskBand> {
        self.bands
            .iter()
            .filter_map(|&(system, level)| HskBand::new(system, level).ok())
            .filter(|band| self.standard == 0 || band.system == self.standard)
            .collect()
    }

    pub fn normalized(mut self) -> Self {
        if !matches!(self.standard, 0 | 2 | 3) {
            return Self::default();
        }
        let bands = self.selected_bands();
        self.bands = bands.iter().map(|band| (band.system, band.level)).collect();
        if self.bands.is_empty() {
            let system = if self.standard == 2 { 2 } else { 3 };
            self.bands.push((system, 1));
        }
        self
    }

    pub fn select_standard(&mut self, standard: u8) {
        if !matches!(standard, 0 | 2 | 3) {
            return;
        }
        self.standard = standard;
        *self = self.clone().normalized();
    }

    pub fn toggle(&mut self, band: HskBand) {
        let key = (band.system, band.level);
        if self.standard != 0 && band.system != self.standard {
            return;
        }
        if self.bands.contains(&key) {
            if self.selected_bands().len() == 1 {
                return;
            }
            self.bands.retain(|value| *value != key);
        } else {
            self.bands.push(key);
        }
        *self = self.clone().normalized();
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewFocus {
    #[default]
    All,
    Practice,
    Recognition,
}

impl ReviewFocus {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::All, "All evidence"),
        (Self::Practice, "Mistakes and practice"),
        (Self::Recognition, "Recognition and retention"),
    ];

    pub const fn includes_practice(self) -> bool {
        matches!(self, Self::All | Self::Practice)
    }

    pub const fn includes_recognition(self) -> bool {
        matches!(self, Self::All | Self::Recognition)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceSubmission {
    #[default]
    OnCompletion,
    Incremental,
}

