use serde::de::DeserializeOwned;
use serde_json::Value;
use zipeek_db::contracts::{DatabaseInfo, HistoryRow};

use crate::{
    AppServices, ServiceError,
    tauri::{Command, commands},
};

pub use crate::tauri::commands::PersonalStorageInfo;

#[derive(Clone, Debug, PartialEq)]
pub struct DatabaseService(pub(crate) AppServices);

impl DatabaseService {
    pub async fn open(&self) -> Result<DatabaseInfo, ServiceError> {
        self.0
            .native()?
            .execute::<commands::DatabaseOpen>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn query<T: DeserializeOwned>(
        &self,
        sql: &str,
        parameters: Vec<Value>,
    ) -> Result<T, ServiceError> {
        let arguments = commands::DatabaseQuery {
            sql: sql.to_owned(),
            parameters,
        };
        self.0
            .native()?
            .invoke(
                <commands::DatabaseQueryCommand as Command>::NAME,
                &arguments,
            )
            .await
            .map_err(ServiceError::from)
    }

    pub async fn commit_history(
        &self,
        session_id: &str,
        evidence: &str,
    ) -> Result<(), ServiceError> {
        let arguments = commands::HistoryCommit {
            session_id: session_id.to_owned(),
            evidence: evidence.to_owned(),
        };
        self.0
            .native()?
            .execute::<commands::HistoryCommitCommand>(&arguments)
            .await
            .map_err(ServiceError::from)
    }

    pub async fn learning_query(&self, query: zipeek_db::learning::queries::LearningQuery) -> Result<Vec<Value>, ServiceError> {
        self.0.native()?.execute::<commands::LearningQueryCommand>(&commands::LearningQueryArguments { query }).await.map_err(ServiceError::from)
    }
    pub async fn history_rows(&self) -> Result<Vec<HistoryRow>, ServiceError> {
        self.0
            .native()?
            .execute::<commands::HistoryRows>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn erase_history(&self) -> Result<(), ServiceError> {
        self.0
            .native()?
            .execute::<commands::HistoryErase>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn erase_learning_progress(&self) -> Result<(), ServiceError> {
        self.0.native()?.execute::<commands::LearningProgressErase>(&()).await.map_err(ServiceError::from)
    }

    pub async fn export_learning_database(&self) -> Result<Vec<u8>, ServiceError> {
        self.0.native()?.execute::<commands::LearningDatabaseExport>(&()).await.map_err(ServiceError::from)
    }

    pub async fn read_word_sets(&self) -> Result<Option<Vec<zipeek_db::word_sets::UserWordSet>>, ServiceError> {
        self.0.native()?.execute::<commands::ReadWordSets>(&()).await.map_err(ServiceError::from)
    }

    pub async fn replace_word_sets(&self, change: zipeek_db::word_sets::ReplaceWordSets) -> Result<(), ServiceError> {
        self.0.native()?.execute::<commands::ReplaceWordSetsCommand>(&commands::ReplaceWordSetsArguments { change }).await.map_err(ServiceError::from)
    }

    pub async fn reset_personal_data(&self) -> Result<(), ServiceError> {
        self.0
            .native()?
            .execute::<commands::ResetPersonalData>(&commands::ResetConfirmation {
                confirmed: true,
            })
            .await
            .map_err(ServiceError::from)
    }

    pub async fn personal_storage_info(&self) -> Result<PersonalStorageInfo, ServiceError> {
        self.0
            .native()?
            .execute::<commands::PersonalStorageInformation>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn personal_storage_reveal(&self) -> Result<(), ServiceError> {
        self.0
            .native()?
            .execute::<commands::PersonalStorageReveal>(&())
            .await
            .map_err(ServiceError::from)
    }
}

