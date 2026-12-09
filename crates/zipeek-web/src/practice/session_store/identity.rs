use std::{fmt, str::FromStr};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::PracticeSessionError;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PracticeSessionId(String);

impl PracticeSessionId {
    pub fn generate() -> Self {
        Self(Uuid::now_v7().to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<Uuid> for PracticeSessionId {
    type Error = PracticeSessionError;

    fn try_from(value: Uuid) -> Result<Self, Self::Error> {
        if value.get_version_num() != 7 {
            return Err(PracticeSessionError::InvalidId);
        }
        Ok(Self(value.to_string()))
    }
}

impl TryFrom<String> for PracticeSessionId {
    type Error = PracticeSessionError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let uuid = Uuid::parse_str(&value).map_err(|_| PracticeSessionError::InvalidId)?;
        if uuid.get_version_num() != 7 || uuid.to_string() != value {
            return Err(PracticeSessionError::InvalidId);
        }
        Ok(Self(value))
    }
}

impl FromStr for PracticeSessionId {
    type Err = PracticeSessionError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::try_from(value.to_owned())
    }
}

impl From<PracticeSessionId> for String {
    fn from(value: PracticeSessionId) -> Self {
        value.0
    }
}

impl fmt::Display for PracticeSessionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PracticeRoundId {
    session: PracticeSessionId,
    ordinal: u64,
}

impl PracticeRoundId {
    pub fn from_step(session: &PracticeSessionId, step_id: &str) -> Result<Self, PracticeSessionError> {
        let (session_id, ordinal) = step_id.rsplit_once(':').ok_or(PracticeSessionError::InvalidResult)?;
        let value = ordinal.parse::<u64>().map_err(|_| PracticeSessionError::InvalidResult)?;
        if session_id != session.as_str() || value.to_string() != ordinal {
            return Err(PracticeSessionError::InvalidResult);
        }
        Ok(Self { session: session.clone(), ordinal: value })
    }

    pub fn event_id(&self) -> String {
        format!("{}/round/{}", self.session, self.ordinal)
    }
}
