use js_sys::Array;
use wasm_bindgen::JsValue;
use zipeek_core::material::MaterialAcquisition;

use super::{
    DbError, PersonalDatabase, duckdb_api::DbConnection, error::js_error,
    personal_history::HistoryLock,
};
use crate::acquisition::{self, AcquisitionOperation};

#[derive(Clone)]
pub struct PersonalMaterialAcquisitions {
    database: PersonalDatabase,
    lock: HistoryLock,
}

impl PersonalMaterialAcquisitions {
    pub fn new(database: PersonalDatabase) -> Self {
        Self {
            lock: HistoryLock::new(database.clone()),
            database,
        }
    }

    pub async fn execute(
        &self,
        operation: AcquisitionOperation,
    ) -> Result<Vec<MaterialAcquisition>, DbError> {
        operation
            .validate()
            .map_err(|error| DbError::Decode(error.to_string()))?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    session
                        .connection()
                        .query(acquisition::INITIALIZE)
                        .await
                        .map_err(|error| js_error("Initializing material acquisitions", error))?;
                    if !operation.requested_sets().is_empty() {
                        let mut transaction = session.begin_transaction().await?;
                        let result = async {
                            for id in operation.requested_sets() {
                                let parameters = Array::of1(&JsValue::from_str(id.as_str()));
                                transaction
                                    .connection()
                                    .execute_prepared(
                                        operation.mutation_sql(),
                                        &parameters,
                                        "Updating material ownership",
                                    )
                                    .await?;
                            }
                            verify(&read(transaction.connection()).await?, &operation)
                        }
                        .await;
                        transaction.complete(result).await?;
                        session
                            .connection()
                            .query("CHECKPOINT")
                            .await
                            .map_err(|error| js_error("Checkpointing acquisitions", error))?;
                    }
                    read(session.connection()).await
                }
                .await;
                let rows = session.finish(result).await?;
                if operation.requested_sets().is_empty() {
                    return Ok(rows);
                }
                let reopened = database.connect().await?;
                let result = async {
                    let rows = read(reopened.connection()).await?;
                    verify(&rows, &operation)?;
                    Ok(rows)
                }
                .await;
                reopened.finish(result).await
            })
            .await
    }
}

fn verify(rows: &[MaterialAcquisition], operation: &AcquisitionOperation) -> Result<(), DbError> {
    if !operation.satisfied_by(rows) {
        return Err(DbError::Decode(
            "Material ownership update was not verified".into(),
        ));
    }
    Ok(())
}

async fn read(connection: &DbConnection) -> Result<Vec<MaterialAcquisition>, DbError> {
    let rows = connection
        .query(acquisition::READ)
        .await
        .map_err(|error| js_error("Reading material acquisitions", error))?;
    serde_wasm_bindgen::from_value(rows).map_err(|error| DbError::Decode(error.to_string()))
}
