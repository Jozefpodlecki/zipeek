mod model;
mod plan;
mod query;
mod sql;

pub use model::{
    NewSentence, NewSentenceSet, SentenceBankError, SentenceRecord, SentenceSetRecord, SetTarget,
};
pub use plan::SentenceBankMutation;
pub use query::{SentenceBankQuery, SentenceBankResponse};

pub(crate) use plan::{MutationPlan, Statement, allocated_id};

pub const INITIALIZE: &str = include_str!("schema.sql");
