use std::{fmt, num::NonZeroU64, str::FromStr};

use crate::WordId;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

fn valid_personal_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SentenceId(String);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SentenceSetId(String);

macro_rules! personal_id {
    ($name:ident) => {
        impl $name {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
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
                if valid_personal_id(value) {
                    Ok(Self(value.to_owned()))
                } else {
                    Err("Expected a 32-character lowercase hexadecimal personal ID")
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(self.as_str())
            }
        }
    };
}

personal_id!(SentenceId);
personal_id!(SentenceSetId);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(NonZeroU64);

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
    use super::{MaterialId, MaterialKind, Revision, SentenceId, SentenceSetId};

    #[test]
    fn personal_ids_follow_word_set_identity_format() {
        let raw = "0123456789abcdef0123456789abcdef";
        let id: SentenceId = raw.parse().unwrap();
        let set: SentenceSetId = raw.parse().unwrap();
        assert_eq!(id.as_str(), raw);
        assert_eq!(set.as_str(), raw);
        assert!(raw.to_uppercase().parse::<SentenceId>().is_err());
        assert!("not an id".parse::<SentenceSetId>().is_err());
        assert_eq!(MaterialId::Sentence(id).kind(), MaterialKind::Sentence);
    }

    #[test]
    fn revisions_cannot_be_zero_or_wrap() {
        assert_eq!(Revision::new(0), None);
        assert_eq!(Revision::INITIAL.next().unwrap().get(), 2);
        assert_eq!(Revision::new(u64::MAX).unwrap().next(), None);
    }
}
