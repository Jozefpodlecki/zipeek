use super::DatabaseError;
use std::env::{self, VarError};

const ENVIRONMENT: &str = "ZIPEEK_DICTIONARY_SCHEMA_VALIDATION";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchemaValidation {
    Strict,
    Operational,
}

impl SchemaValidation {
    pub fn from_environment() -> Result<Self, DatabaseError> {
        match env::var(ENVIRONMENT) {
            Ok(value) => Self::parse(Some(&value), cfg!(debug_assertions)),
            Err(VarError::NotPresent) => Self::parse(None, cfg!(debug_assertions)),
            Err(error) => Err(DatabaseError::Operation(format!(
                "Invalid {ENVIRONMENT}: {error}"
            ))),
        }
    }

    fn parse(value: Option<&str>, development: bool) -> Result<Self, DatabaseError> {
        match value {
            None | Some("auto") | Some("automatic") => Ok(if development {
                Self::Operational
            } else {
                Self::Strict
            }),
            Some("strict") => Ok(Self::Strict),
            Some("disabled") => Ok(Self::Operational),
            Some(value) => Err(DatabaseError::Operation(format!(
                "Invalid {ENVIRONMENT}: {value:?}; expected auto, strict or disabled"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_policy_distinguishes_development_and_release() {
        assert_eq!(
            SchemaValidation::parse(None, true).unwrap(),
            SchemaValidation::Operational
        );
        assert_eq!(
            SchemaValidation::parse(Some("auto"), false).unwrap(),
            SchemaValidation::Strict
        );
        assert_eq!(
            SchemaValidation::parse(Some("strict"), true).unwrap(),
            SchemaValidation::Strict
        );
        assert_eq!(
            SchemaValidation::parse(Some("disabled"), false).unwrap(),
            SchemaValidation::Operational
        );
        assert!(SchemaValidation::parse(Some("bogus"), true).is_err());
    }
}
