use crate::WordId;
use std::error::Error as StdError;
use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvalidWorldId;

impl fmt::Display for InvalidWorldId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Expected a stable lowercase identifier of at most 96 characters")
    }
}

impl StdError for InvalidWorldId {}

macro_rules! identity {
    ($name:ident) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(String);

        impl $name {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl FromStr for $name {
            type Err = InvalidWorldId;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                if !value.is_empty()
                    && value.len() <= 96
                    && value.as_bytes()[0].is_ascii_lowercase()
                    && value.bytes().all(|byte| {
                        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'
                    })
                    && !value.ends_with('-')
                    && !value.contains("--")
                {
                    Ok(Self(value.to_owned()))
                } else {
                    Err(InvalidWorldId)
                }
            }
        }

        impl TryFrom<String> for $name {
            type Error = InvalidWorldId;
            fn try_from(value: String) -> Result<Self, Self::Error> {
                value.parse()
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(self.as_str())
            }
        }
    };
}

identity!(WorldRegionId);
identity!(WorldFeatureId);
identity!(MaterialSetId);
identity!(PinyinItemId);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AcquisitionKind {
    Vocabulary,
    Grammar,
    Character,
    Radical,
    Pinyin,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldRegion {
    pub id: WorldRegionId,
    pub title: String,
    pub display_order: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldFeature {
    pub id: WorldFeatureId,
    pub region_id: WorldRegionId,
    pub title: String,
    pub display_order: u32,
    pub set_count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterialSet {
    pub id: MaterialSetId,
    pub kind: AcquisitionKind,
    pub title: String,
    pub description: String,
    pub member_count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AcquirableMaterial {
    Vocabulary(WordId),
    Grammar(u32),
    Character(char),
    Radical(u16),
    Pinyin(PinyinItemId),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterialAcquisition {
    pub set_id: MaterialSetId,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_reject_coordinates_markup_and_unbounded_input() {
        for value in [
            "",
            "0",
            "Map",
            "a--b",
            "a-",
            "a/b",
            "<path>",
            &"a".repeat(97),
        ] {
            assert!(value.parse::<WorldFeatureId>().is_err());
        }
        assert!("river-jade-7".parse::<WorldFeatureId>().is_ok());
    }
}
