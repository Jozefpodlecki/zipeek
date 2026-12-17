use serde::{Deserialize, Serialize};
use std::{error::Error, fmt, num::NonZeroU32};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdentityError;

impl fmt::Display for IdentityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("identifier must be positive")
    }
}

impl Error for IdentityError {}

macro_rules! positive_id {
    ($name:ident) => {
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(NonZeroU32);

        impl $name {
            pub fn new(value: u32) -> Result<Self, IdentityError> {
                NonZeroU32::new(value).map(Self).ok_or(IdentityError)
            }

            pub const fn get(self) -> u32 {
                self.0.get()
            }
        }
    };
}

positive_id!(LexicalEntryId);
positive_id!(SenseId);
positive_id!(ExampleSentenceId);
positive_id!(CategoryId);
positive_id!(SourceSnapshotId);
positive_id!(SourceRecordId);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GrammarPatternId(u32);

impl GrammarPatternId {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelProvenance {
    pub provider: String,
    pub model: String,
}


#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LexicalReference {
    pub entry_id: LexicalEntryId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sense_id: Option<SenseId>,
}
