use zipeek_pedagogy::learning::LearningEvent;
use crate::learning::{recording_plan, arrow::Layout, simulation::BatchInsert};
use crate::wasm::{DbError, personal_storage::PersonalDatabase};
use super::super::PersonalHistoryError;
use super::PersonalLearningHistory;
use super::connection::{initialize, checkpoint};
use super::inserts::execute_learning_inserts;
use super::query::read_event;
use super::recognition::update_recognition;

impl PersonalLearningHistory {
    pub async fn commit(&self, id: &str, evidence: &str) -> Result<(), DbError> {
        let plan = recording_plan(id, evidence).map_err(PersonalHistoryError::Recording)?;
        let mut plan: Vec<_> = plan
            .into_iter()
            .map(|statement| BatchInsert {
                sql: statement.sql.into(),
                operation: "Recording learning evidence",
                parameters: statement.parameters,
            })
            .collect();

        plan.sort_by_key(Layout::of);
        let id = id.to_owned();
        let evidence = evidence.to_owned();
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let first = write_learning_event(&database, &id, &evidence, &plan, true).await;
                match first {
                    Err(original) if original.is_arrow_import_failure() => {

                        write_learning_event(&database, &id, &evidence, &plan, false)
                            .await
                            .map_err(|recovery| PersonalHistoryError::LearningRecovery {
                                original: Box::new(original),
                                recovery: Box::new(recovery),
                            })?;
                    }
                    result => result?,
                }
                let reopened = database.connect().await?;
                let verified = async {
                    if read_event(reopened.connection(), &id).await?.as_deref()
                        != Some(evidence.as_str())
                    {
                        return Err(PersonalHistoryError::EventReadBack(id.clone()).into());
                    }
                    Ok(())
                }
                .await;
                reopened.finish(verified).await
            })
            .await
    }
}

async fn write_learning_event(
    database: &PersonalDatabase,
    id: &str,
    evidence: &str,
    plan: &[BatchInsert],
    use_arrow: bool,
) -> Result<(), DbError> {
    let mut session = database.connect().await?;
    let result = async {
        initialize(session.connection()).await?;
        let mut transaction = session.begin_transaction().await?;
        let operation = async {
            if let Some(saved) = read_event(transaction.connection(), id).await? {
                return if saved == evidence {
                    Ok(())
                } else {
                    Err(PersonalHistoryError::ConflictingEvent(id.to_owned()).into())
                };
            }
            execute_learning_inserts(
                transaction.connection(),
                plan,
                use_arrow,
                &mut |_, _| {},
                &mut |_| {},
            )
            .await?;
            let event = LearningEvent::decode(evidence).map_err(PersonalHistoryError::Recording)?;
            update_recognition(transaction.connection(), &event).await
        }
        .await;
        transaction.complete(operation).await?;
        checkpoint(session.connection(), "Checkpointing learning event").await
    }
    .await;
    session.finish(result).await
}
