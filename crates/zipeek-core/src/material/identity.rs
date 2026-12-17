use std::{
    fmt,
    num::{NonZeroI64, NonZeroU64},
    str::FromStr,
};

use crate::WordId;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SentenceId(NonZeroI64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SentenceSetId(NonZeroI64);

macro_rules! personal_id {
    ($name:ident) => {
        impl $name {
            pub const fn new(value: i64) -> Option<Self> {
                if value > 0 {
                    match NonZeroI64::new(value) {
                        Some(value) => Some(Self(value)),
                        None => None,
                    }
                } else {
                    None
                }
            }

            pub const fn get(self) -> i64 {
                self.0.get()
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.to_string())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                String::deserialize(deserializer)?
                    .parse()
                    .map_err(D::Error::custom)
            }
        }

        impl FromStr for $name {
            type Err = &'static str;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                value
                    .parse::<i64>()
                    .ok()
                    .filter(|number| number.to_string() == value)
                    .and_then(Self::new)
                    .ok_or("Expected a canonical positive signed 64-bit decimal identity")
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.get().fmt(formatter)
            }
        }
    };
}

personal_id!(SentenceId);
personal_id!(SentenceSetId);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(NonZeroU64);

impl Serialize for Revision {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { serializer.serialize_str(&self.get().to_string()) }
}
impl<'de> Deserialize<'de> for Revision {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        value.parse::<u64>().ok().filter(|number| number.to_string() == value).and_then(Self::new).ok_or_else(|| D::Error::custom("Invalid revision"))
    }
}

impl Revision {
    pub const INITIAL: Self = Self(NonZeroU64::MIN);

    pub fn new(value: u64) -> Option<Self> {
        NonZeroU64::new(value).map(Self)
    }

    pub const fn get(self) -> u64 {
        self.0.get()
    }

    pub fn next(self) -> Option<Self> {
        Self::new(self.get().checked_add(1)?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MaterialKind {
    Word,
    Character,
    Sentence,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MaterialId {
    Word(WordId),
    Character(char),
    Sentence(SentenceId),
}

impl MaterialId {
    pub const fn kind(&self) -> MaterialKind {
        match self {
            Self::Word(_) => MaterialKind::Word,
            Self::Character(_) => MaterialKind::Character,
            Self::Sentence(_) => MaterialKind::Sentence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_ids_are_exact_positive_decimal_integers() {
        for raw in ["1", "9007199254740993", "9223372036854775807"] {
            let id: SentenceId = raw.parse().unwrap();
            let set: SentenceSetId = raw.parse().unwrap();
            assert_eq!(id.to_string(), raw);
            assert_eq!(set.to_string(), raw);
            assert_eq!(MaterialId::Sentence(id).kind(), MaterialKind::Sentence);
        }
        for raw in [
            "",
            "0",
            "-1",
            "+1",
            "01",
            " 1",
            "1.0",
            "1e3",
            "9223372036854775808",
            "abcdef",
        ] {
            assert!(raw.parse::<SentenceId>().is_err());
            assert!(raw.parse::<SentenceSetId>().is_err());
        }
        assert!(SentenceId::new(0).is_none());
        assert!(SentenceSetId::new(-1).is_none());
    }

    #[test]
    fn revisions_cannot_be_zero_or_wrap() {
        assert_eq!(Revision::new(0), None);
        assert_eq!(Revision::INITIAL.next().unwrap().get(), 2);
        assert_eq!(Revision::new(u64::MAX).unwrap().next(), None);
    }
}
