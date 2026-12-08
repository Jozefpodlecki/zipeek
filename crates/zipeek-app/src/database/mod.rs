mod client;
mod connections;
mod error;
mod query;
#[cfg(debug_assertions)]
mod refinement;
#[cfg(debug_assertions)]
pub use refinement::{EntryEvidence, ResearchQuery};
mod reset;
mod worker;

pub use client::{NativeDatabase, PersonalStorageInfo};
pub use error::DatabaseError;

#[cfg(test)]
use connections::{NativeConnections, checkpoint_personal, export_learning_snapshot, extract_storage_version, memory_connection, open_dictionary_connection, open_personal_connection};
#[cfg(not(test))]
use connections::NativeConnections;
#[cfg(test)]
use query::{execute_json, read_only_query};
#[cfg(test)]
mod tests;
