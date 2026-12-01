mod error;
mod manifest;
mod source_file;
mod verify;

pub use error::InputError;
pub use source_file::SourceFile;
pub use verify::{VerifiedFile, VerifiedInputs, VerifiedSource, verify, verify_source_index};

mod staged_csv;
pub(crate) use staged_csv::StagedCsv;
