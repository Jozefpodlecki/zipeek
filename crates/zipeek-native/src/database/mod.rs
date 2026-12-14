use std::path::PathBuf;
use zipeek_db::resource_settings::DatabaseResourceSettings;

mod client;
mod connections;
mod diagnostics_log;
mod error;
mod fts;
mod lifecycle;
mod profiling;
mod query;
#[cfg(all(feature = "refinement", debug_assertions))]
mod refinement;
#[cfg(all(feature = "refinement", debug_assertions))]
pub use refinement::{EntryEvidence, ResearchQuery};
mod reset;
mod resources;
mod settings;
mod schema_validation;
pub use settings::ResourceSettingsStore;
mod storage;
mod wal;
mod worker;

pub use client::NativeDatabase;
pub use error::DatabaseError;

#[cfg(not(test))]
use connections::NativeConnections;
#[cfg(test)]
use connections::{
    NativeConnections, attach_dictionary, checkpoint_personal, export_learning_snapshot,
    extract_storage_version, memory_connection, open_personal_connection,
};
#[cfg(test)]
use query::{execute_json, read_only_query};
#[cfg(test)]
mod tests;

#[derive(Clone, Debug)]
pub enum DictionarySource {
    Desktop { resource: Option<PathBuf>, staged: PathBuf },
    AppPrivate(PathBuf),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DictionaryAccess {
    ReadOnly,
    DevelopmentWritable,
}

#[derive(Clone, Debug)]
pub enum FtsProvider {
    SignedExtension { resource: Option<PathBuf>, development_fallback: Option<PathBuf> },
    BuiltIn,
}

#[derive(Clone, Debug)]
pub struct DatabasePaths {
    pub dictionary: DictionarySource,
    pub personal: Option<PathBuf>,
    pub fts: FtsProvider,
    pub access: DictionaryAccess,
    pub temporary_directory: Option<PathBuf>,
    pub resources: DatabaseResourceSettings,
    pub diagnostics_directory: PathBuf,
}
