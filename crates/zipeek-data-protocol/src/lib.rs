mod codec;
mod coverage;
mod identity;
mod model;
mod validation;
mod wire;

pub use codec::{CodecError, decode_dictionary, encode_dictionary};
pub use coverage::{CoverageAudit, SourceCoverage, audit_coverage};
pub use identity::{
    CategoryId, GrammarPatternId, IdentityError, LexicalEntryId, SenseId, SourceRecordId,
    SourceSnapshotId,
};
pub use model::{
    CategoryDefinition, Dictionary, EntryKind, ExpressionSubtype, FormKind, GrammarLink,
    GrammarRole, GrammaticalClass, Hsk2Band, Hsk3Band, HskMembership, LexicalEntry, LexicalForm,
    LexicalReference, LexicalRelation, LexicalSense, RelationKind, ReviewStatus, SourceKind,
    SourceLicenseStatus, SourceOmission, SourceReference, SourceSnapshot, UsageExample,
    UsageQualifier,
};
pub use validation::{ValidationError, validate_dictionary};

pub const SCHEMA_VERSION: u32 = 1;

#[cfg(test)]
mod tests;
