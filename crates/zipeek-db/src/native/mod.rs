pub mod acquisition;
mod dictionary_schema;
mod generator;
pub mod learning;
mod parameters;
mod query_timing;
pub mod refinement;
pub mod sentence_bank;
mod session;
mod transaction;
mod exercise_catalogue;
mod visual;

pub use duckdb_neo::{
    Error, Parameters, QueryParameter,
    connection::{Connection, InterruptHandle},
    environment::{Environment, StorageLocation},
};
pub use dictionary_schema::{DictionarySchemaReport, SchemaInspectionError, SchemaMismatch, SchemaVersionReport, inspect_dictionary_schema};
pub use generator::{DbError, GeneratorDatabase};
pub use parameters::{QueryParameters, owned_parameters};
pub use query_timing::{QueryPhases, QueryTimer};
pub use session::{DatabaseSession, RowError, StatementError};
pub use transaction::{Transaction, TransactionFailure};

#[cfg(test)]
mod learning_tests;
