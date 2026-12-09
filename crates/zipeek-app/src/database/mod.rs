mod client;
mod connections;
mod error;
mod fts;
mod query;
#[cfg(debug_assertions)]
mod refinement;
#[cfg(debug_assertions)]
pub use refinement::{EntryEvidence, ResearchQuery};
mod reset;
mod resources;
mod worker;

pub use client::{NativeDatabase, PersonalStorageInfo};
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
