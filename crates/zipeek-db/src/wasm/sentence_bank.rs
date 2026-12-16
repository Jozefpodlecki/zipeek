use js_sys::Array;
use serde_json::Value;
use wasm_bindgen::JsValue;

use super::personal_history::HistoryLock;
use super::personal_storage::PersonalDatabase;
use super::{DbError, duckdb_api::DbConnection, error::js_error};
use crate::sentence_bank::{
    INITIALIZE, MutationPlan, SentenceBankMutation, SentenceBankQuery, SentenceBankResponse,
    Statement, allocated_id,
};

#[derive(Clone)]
pub struct PersonalSentenceBank {
    database: PersonalDatabase,
    lock: HistoryLock,
}

impl PersonalSentenceBank {
    pub fn new(database: PersonalDatabase) -> Self {
        Self {
            lock: HistoryLock::new(database.clone()),
            database,
        }
    }

    pub async fn query(&self, query: SentenceBankQuery) -> Result<SentenceBankResponse, DbError> {
        let plan = query.plan()?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    Ok(plan.decode(read(session.connection(), &plan.statement).await?)?)
                }
                .await;
                session.finish(result).await
            })
            .await
    }

    pub async fn mutate(
        &self,
        change: SentenceBankMutation,
    ) -> Result<SentenceBankResponse, DbError> {
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = async {
                        let allocated = match change.allocation() {
                            Some(statement) => Some(allocated_id(
                                &read(transaction.connection(), &statement).await?,
                            )?),
                            None => None,
                        };
                        let plan = change.plan(allocated.as_deref())?;
                        apply(transaction.connection(), &plan).await?;
                        Ok(plan)
                    }
                    .await;
                    let plan = transaction.complete(operation).await?;
                    session
                        .connection()
                        .query("CHECKPOINT")
                        .await
                        .map_err(|error| js_error("Checkpointing Sentence Bank", error))?;
                    Ok(plan)
                }
                .await;
                let plan = session.finish(result).await?;
                let reopened = database.connect().await?;
                let result = verify(reopened.connection(), &plan).await;
                reopened.finish(result).await?;
                Ok(plan.expected)
            })
            .await
    }
}

async fn initialize(connection: &DbConnection) -> Result<(), DbError> {
    connection
        .query(INITIALIZE)
        .await
        .map_err(|error| js_error("Initializing Sentence Bank schema", error))?;
    Ok(())
}

async fn apply(connection: &DbConnection, plan: &MutationPlan) -> Result<(), DbError> {
    for guard in &plan.guards {
        guard.check(&read(connection, &guard.statement).await?)?;
    }
    for statement in &plan.writes {
        execute(connection, statement).await?;
    }
    verify(connection, plan).await
}

async fn verify(connection: &DbConnection, plan: &MutationPlan) -> Result<(), DbError> {
    for guard in &plan.postconditions {
        guard.check(&read(connection, &guard.statement).await?)?;
    }
    plan.verify(read(connection, &plan.readback.statement).await?)?;
    Ok(())
}

async fn execute(connection: &DbConnection, statement: &Statement) -> Result<JsValue, DbError> {
    let parameters = Array::new();
    for value in &statement.parameters {
        let parameter = if value.is_null() {
            JsValue::NULL
        } else {
            serde_wasm_bindgen::to_value(value)
                .map_err(|error| DbError::Decode(error.to_string()))?
        };
        parameters.push(&parameter);
    }
    Ok(connection
        .execute_prepared(
            &statement.sql,
            &parameters,
            "Executing Sentence Bank statement",
        )
        .await?)
}

async fn read(connection: &DbConnection, statement: &Statement) -> Result<Vec<Value>, DbError> {
    serde_wasm_bindgen::from_value(execute(connection, statement).await?)
        .map_err(|error| DbError::Decode(error.to_string()))
}
