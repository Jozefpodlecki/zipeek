mod baseline;
mod hsk;
mod index;
mod records;
#[cfg(test)]
mod tests;
mod tools;

pub use baseline::{Baseline, canonical_digest};
pub use hsk::{HskError, HskEvidence};
pub use index::{SourceIndex, entry_sources};
pub use records::{CrossReference, ReferenceKind, SourceRecord, numeric};
pub use tools::{editorial_registry, invoke, registry};

#[cfg(test)]
pub use records::cedict;
