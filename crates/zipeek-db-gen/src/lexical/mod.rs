mod error;
mod importer;
mod ingestion;
mod repository;
mod source;
mod supplementary;

pub use error::LexicalImportError;
pub use importer::import;
pub use importer::import_difficulty;
pub use importer::import_reconciled;
pub use ingestion::IngestionSummary;
pub(crate) use ingestion::ingest;
pub use repository::TABLES;
pub use source::CompiledDictionary;

#[cfg(test)]
mod tests;
