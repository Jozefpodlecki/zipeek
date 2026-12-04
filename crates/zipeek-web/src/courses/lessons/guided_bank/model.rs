use std::collections::BTreeSet;

use super::catalogue::{
    ACTIVITIES, DESCRIPTIONS_ACTIVITIES, POSSESSION_QUANTITY_ACTIVITIES, TIME_PLACE_ACTIVITIES,
    WANTS_ABILITIES_ACTIVITIES,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuidedKind {
    SentenceBuilder,
    SentenceTransformation,
}

#[derive(Clone, Copy, Debug)]
pub struct GuidedActivity {
    pub id: &'static str,
    pub kind: GuidedKind,
    pub title: &'static str,
    pub instruction: &'static str,
    pub source: &'static str,
    pub target_pattern: &'static str,
    pub bank: &'static [&'static str],
    pub presented_order: &'static [usize],
    pub accepted_orders: &'static [&'static [usize]],
    pub explanation: &'static str,
    pub incorrect_feedback: &'static str,
}

impl GuidedActivity {
    pub fn assembled(&self, positions: &[usize]) -> Option<String> {
        if positions.iter().any(|&id| id >= self.bank.len()) {
            return None;
        }
        let mut visited = BTreeSet::new();
        if positions.iter().any(|id| !visited.insert(*id)) {
            return None;
        }
        Some(
            positions
                .iter()
                .map(|&id| self.bank[id])
                .collect::<String>(),
        )
    }

    pub fn accepts(&self, positions: &[usize]) -> bool {
        self.accepted_orders.contains(&positions)
    }

    pub fn reference_answer(&self) -> String {
        self.accepted_orders
            .first()
            .and_then(|order| self.assembled(order))
            .unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuidedCourse {
    #[default]
    Intro,
    TimePlace,
    PossessionQuantity,
    Descriptions,
    WantsAbilities,
}

impl GuidedCourse {
    pub fn region(self) -> usize {
        match self {
            Self::Intro => 1,
            Self::TimePlace => 2,
            Self::PossessionQuantity => 3,
            Self::Descriptions => 4,
            Self::WantsAbilities => 5,
        }
    }

    pub fn from_region(region: usize) -> Option<Self> {
        match region {
            1 => Some(Self::Intro),
            2 => Some(Self::TimePlace),
            3 => Some(Self::PossessionQuantity),
            4 => Some(Self::Descriptions),
            5 => Some(Self::WantsAbilities),
            _ => None,
        }
    }

    pub fn activities(self) -> &'static [GuidedActivity] {
        match self {
            Self::Intro => &ACTIVITIES,
            Self::TimePlace => &TIME_PLACE_ACTIVITIES,
            Self::PossessionQuantity => &POSSESSION_QUANTITY_ACTIVITIES,
            Self::Descriptions => &DESCRIPTIONS_ACTIVITIES,
            Self::WantsAbilities => &WANTS_ABILITIES_ACTIVITIES,
        }
    }
}
