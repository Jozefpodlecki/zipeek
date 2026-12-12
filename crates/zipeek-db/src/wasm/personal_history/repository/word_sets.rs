use super::super::PersonalHistoryError;
use super::PersonalLearningHistory;
use super::connection::{checkpoint, decode_rows, initialize, parameters};
use crate::wasm::{DbError, DuckDb, duckdb_api::DbConnection};
use crate::word_sets::{self, READ_MEMBERS, READ_SETS, READ_STATE, ReplaceWordSets, UserWordSet};
use js_sys::Array;
use serde::de::DeserializeOwned;

impl PersonalLearningHistory {
    pub async fn word_sets(&self) -> Result<Option<Vec<UserWordSet>>, DbError> {
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    read_word_sets(session.connection()).await
                }
                .await;
                session.finish(result).await
            })
            .await
    }

    pub async fn replace_word_sets(
        &self,
        dictionary: &DuckDb,
        change: ReplaceWordSets,
    ) -> Result<(), DbError> {
        change
            .validate()
            .map_err(PersonalHistoryError::Validation)?;
        if let Some(sets) = &change.replacement {
            for check in word_sets::member_checks(sets).map_err(PersonalHistoryError::Validation)? {
                let statement = check.statement();
                let rows = dictionary
                    .query(statement.sql, statement.parameters)
                    .await?;
                check
                    .verify(rows)
                    .map_err(PersonalHistoryError::WordSetMembership)?;
            }
        }
        let statements = change
            .statements()
            .map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = async {
                        let current = read_word_sets(transaction.connection()).await?;
                        change
                            .check_current(&current)
                            .map_err(PersonalHistoryError::Validation)?;
                        for statement in statements {
                            let params = parameters(&statement.parameters)?;
                            transaction
                                .connection()
                                .execute_prepared(
                                    statement.sql,
                                    &params,
                                    "Writing Word Set records",
                                )
                                .await?;
                        }
                        if read_word_sets(transaction.connection()).await? != change.replacement {
                            return Err(PersonalHistoryError::WordSetReadBack("transaction").into());
                        }
                        Ok(())
                    }
                    .await;
                    transaction.complete(operation).await?;
                    checkpoint(session.connection(), "Checkpointing Word Sets").await
                }
                .await;
                session.finish(result).await?;
                let reopened = database.connect().await?;
                let verified = async {
                    if read_word_sets(reopened.connection()).await? != change.replacement {
                        return Err(PersonalHistoryError::WordSetReadBack("commit").into());
                    }
                    Ok(())
                }
                .await;
                reopened.finish(verified).await
            })
            .await
    }
}

async fn read_word_sets(connection: &DbConnection) -> Result<Option<Vec<UserWordSet>>, DbError> {
    async fn rows<T: DeserializeOwned>(
        connection: &DbConnection,
        sql: &str,
    ) -> Result<Vec<T>, DbError> {
        let raw = connection
            .execute_prepared(sql, &Array::new(), "Reading Word Set records")
            .await?;
        decode_rows(raw)
    }

    let state = rows(connection, READ_STATE).await?;
    let sets = rows(connection, READ_SETS).await?;
    let members = rows(connection, READ_MEMBERS).await?;
    word_sets::assemble(state, sets, members)
        .map_err(|error| PersonalHistoryError::Validation(error).into())
}
