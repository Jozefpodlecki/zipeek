mod codec;
mod coverage;
pub mod difficulty;
mod difficulty_codec;
mod examples;
mod identity;
mod model;
mod validation;
mod wire;
pub mod visual;
mod visual_codec;

pub use codec::{CodecError, decode_dictionary, encode_dictionary};
pub use coverage::{CategoryAssignmentDiagnostic, CategoryAssignmentDiagnosticKind, CoverageAudit, SourceCoverage, audit_category_assignments, audit_coverage};
pub use examples::{EntryExampleSentence, ExampleSentence, ModelProvenance, SentenceSourceKind};
pub use identity::{
    CategoryId, ExampleSentenceId, GrammarPatternId, IdentityError, LexicalEntryId, SenseId,
    SourceRecordId, SourceSnapshotId,
};
pub use model::{
    CategoryDefinition, Dictionary, EntryKind, ExpressionSubtype, FormKind, GrammarLink,
    GrammarRole, GrammaticalClass, Hsk2Band, Hsk3Band, HskMembership, LexicalEntry, LexicalForm,
    LexicalReference, LexicalRelation, LexicalSense, RelationKind, ReviewStatus, SourceKind,
    SourceLicenseStatus, SourceOmission, SourceReference, SourceSnapshot, UsageExample,
    UsageQualifier,
};
pub use validation::{ValidationError, validate_dictionary};

pub const SCHEMA_VERSION: u32 = 2;

#[cfg(test)]
mod tests;
