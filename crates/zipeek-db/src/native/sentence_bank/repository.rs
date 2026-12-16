use serde_json::Value;
use thiserror::Error;

use crate::native::owned_parameters;
use crate::native::{
    Connection, DatabaseSession, QueryParameters, RowError, StatementError, TransactionFailure,
};
use crate::sentence_bank::{
    INITIALIZE, MutationPlan, SentenceBankError, SentenceBankMutation, SentenceBankQuery,
    SentenceBankResponse, Statement, allocated_id,
};

#[derive(Debug, Error)]
pub enum SentenceBankStorageError {
    #[error(transparent)]
    Data(#[from] SentenceBankError),
    #[error(transparent)]
    Statement(#[from] StatementError),
    #[error(transparent)]
    Row(#[from] RowError),
    #[error("Invalid Sentence Bank SQL parameter")]
    InvalidParameter,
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
            self.0.execute(sql)?;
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

    pub fn mutate(
        &self,
        change: SentenceBankMutation,
    ) -> Result<SentenceBankResponse, SentenceBankStorageError> {
        let plan = self
            .0
            .with_transaction(|_| {
                let allocated = match change.allocation() {
                    Some(statement) => {
                        let rows = self.read(&statement)?;
                        Some(allocated_id(&rows)?)
                    }
                    None => None,
                };
                let plan = change.plan(allocated.as_deref())?;
                self.apply(&plan)?;
                Ok(plan)
            })
            .map_err(|error| match error {
                TransactionFailure::Operation(error) => error,
                other => SentenceBankStorageError::Transaction(Box::new(other)),
            })?;
        self.verify(&plan)?;
        Ok(plan.expected)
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
            .map_err(|_| SentenceBankStorageError::InvalidParameter)?;
        let borrowed = owned.iter().map(|value| value.as_ref()).collect::<Vec<_>>();
        self.0
            .execute_with(&statement.sql, QueryParameters::new(&borrowed))?;
        Ok(())
    }

    fn read(&self, statement: &Statement) -> Result<Vec<Value>, SentenceBankStorageError> {
        let owned = owned_parameters(&statement.parameters)
            .map_err(|_| SentenceBankStorageError::InvalidParameter)?;
        let borrowed = owned.iter().map(|value| value.as_ref()).collect::<Vec<_>>();
        Ok(self
            .0
            .read_rows(&statement.sql, QueryParameters::new(&borrowed), None)?)
    }
}
