use serde_json::Value;
use thiserror::Error;

use super::super::personal_parameters::owned_parameters;
use super::super::{
    Connection, DatabaseSession, Error as DuckDbError, Parameters, TransactionFailure,
};
use crate::sentence_bank::{
    INITIALIZE, MutationPlan, SentenceBankError, SentenceBankMutation, SentenceBankQuery,
    SentenceBankResponse, Statement,
};

#[derive(Debug, Error)]
pub enum SentenceBankStorageError {
    #[error(transparent)]
    Data(#[from] SentenceBankError),
    #[error("Sentence Bank database operation failed: {0}")]
    Database(#[from] DuckDbError),
    #[error("Invalid Sentence Bank SQL parameter")]
    InvalidParameter,
    #[error("Null Sentence Bank result row")]
    NullRow,
    #[error("Sentence Bank database row decoding failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Transaction(#[from] Box<TransactionFailure<SentenceBankStorageError>>),
}

pub struct NativeSentenceBank<'a>(DatabaseSession<'a>);

impl<'a> NativeSentenceBank<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self(DatabaseSession::new(connection))
    }

    pub fn initialize(&self) -> Result<(), SentenceBankStorageError> {
        for sql in INITIALIZE.split(';').filter(|sql| !sql.trim().is_empty()) {
            self.0.connection().execute(sql, Parameters::None)?;
        }
        Ok(())
    }

    pub fn query(
        &self,
        query: SentenceBankQuery,
    ) -> Result<SentenceBankResponse, SentenceBankStorageError> {
        let plan = query.plan()?;
        Ok(plan.decode(self.read(&plan.statement)?)?)
    }

    pub fn mutate(&self, change: SentenceBankMutation) -> Result<(), SentenceBankStorageError> {
        let plan = change.plan()?;
        self.0
            .with_transaction(|_| self.apply(&plan))
            .map_err(|error| match error {
                TransactionFailure::Operation(error) => error,
                other => SentenceBankStorageError::Transaction(Box::new(other)),
            })?;
        self.verify(&plan)
    }

    fn apply(&self, plan: &MutationPlan) -> Result<(), SentenceBankStorageError> {
        for guard in &plan.guards {
            guard.check(&self.read(&guard.statement)?)?;
        }
        for statement in &plan.writes {
            self.execute(statement)?;
        }
        self.verify(plan)
    }

    fn verify(&self, plan: &MutationPlan) -> Result<(), SentenceBankStorageError> {
        for guard in &plan.postconditions {
            guard.check(&self.read(&guard.statement)?)?;
        }
        plan.verify(self.read(&plan.readback.statement)?)?;
        Ok(())
    }

    fn execute(&self, statement: &Statement) -> Result<(), SentenceBankStorageError> {
        let owned = owned_parameters(&statement.parameters)
            .ok_or(SentenceBankStorageError::InvalidParameter)?;
        let borrowed = owned.iter().map(|value| value.as_ref()).collect::<Vec<_>>();
        self.0
            .connection()
            .execute(&statement.sql, Parameters::Positional(&borrowed))?;
        Ok(())
    }

    fn read(&self, statement: &Statement) -> Result<Vec<Value>, SentenceBankStorageError> {
        let owned = owned_parameters(&statement.parameters)
            .ok_or(SentenceBankStorageError::InvalidParameter)?;
        let borrowed = owned.iter().map(|value| value.as_ref()).collect::<Vec<_>>();
        let sql = format!(
            "SELECT to_json(row_value)::VARCHAR FROM ({}) row_value",
            statement.sql
        );
        let mut result = self
            .0
            .connection()
            .query(sql.as_str(), Parameters::Positional(&borrowed))?;
        let mut rows = Vec::new();
        while let Some(chunk) = result.next_chunk()? {
            for value in chunk.get_vector_at::<String>(0)?.reader()?.iter() {
                let json = value.ok_or(SentenceBankStorageError::NullRow)?;
                rows.push(serde_json::from_str(json)?);
            }
        }
        Ok(rows)
    }
}
