//! Personal Sentence Bank persistence contracts, shared by both database runtimes.
mod model;
mod plan;
mod query;
mod sql;

pub use model::{SentenceBankError, SentenceRecord, SentenceSetRecord, SetTarget};
pub use plan::SentenceBankMutation;
pub use query::{SentenceBankQuery, SentenceBankResponse};

pub(crate) use plan::{Guard, MutationPlan, Statement};
pub(crate) use query::QueryPlan;

pub const INITIALIZE: &str = include_str!("schema.sql");
