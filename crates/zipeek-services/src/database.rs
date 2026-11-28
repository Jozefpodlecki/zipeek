use serde::de::DeserializeOwned;
use serde_json::Value;
use zipeek_db::contracts::{DatabaseInfo, HistoryRow};

use crate::{
    AppServices, ServiceFactory,
    tauri::{Command, commands},
};

pub use crate::tauri::commands::PersonalStorageInfo;

#[derive(Clone)]
pub struct DatabaseService(pub(crate) AppServices);

impl DatabaseService {
    pub async fn open(&self) -> Result<DatabaseInfo, String> {
        self.0
            .native()
            .map_err(|error| error.to_string())?
            .execute::<commands::DatabaseOpen>(&())
            .await
            .map_err(|error| error.to_string())
    }

    pub async fn query<T: DeserializeOwned>(
        &self,
        sql: &str,
        parameters: Vec<Value>,
    ) -> Result<T, String> {
        let arguments = commands::DatabaseQuery {
            sql: sql.to_owned(),
            parameters,
        };
        self.0
            .native()
            .map_err(|error| error.to_string())?
            .invoke(
                <commands::DatabaseQueryCommand as Command>::NAME,
                &arguments,
            )
            .await
            .map_err(|error| error.to_string())
    }

    pub async fn commit_history(&self, session_id: &str, evidence: &str) -> Result<(), String> {
        let arguments = commands::HistoryCommit {
            session_id: session_id.to_owned(),
            evidence: evidence.to_owned(),
        };
        self.0
            .native()
            .map_err(|error| error.to_string())?
            .execute::<commands::HistoryCommitCommand>(&arguments)
            .await
            .map_err(|error| error.to_string())
    }

    pub async fn history_rows(&self) -> Result<Vec<HistoryRow>, String> {
        self.0
            .native()
            .map_err(|error| error.to_string())?
            .execute::<commands::HistoryRows>(&())
            .await
            .map_err(|error| error.to_string())
    }

    pub async fn erase_history(&self) -> Result<(), String> {
        self.0
            .native()
            .map_err(|error| error.to_string())?
            .execute::<commands::HistoryErase>(&())
            .await
            .map_err(|error| error.to_string())
    }

    pub async fn reset_personal_data(&self) -> Result<(), String> {
        self.0
            .native()
            .map_err(|error| error.to_string())?
            .execute::<commands::ResetPersonalData>(&commands::ResetConfirmation {
                confirmed: true,
            })
            .await
            .map_err(|error| error.to_string())
    }

    pub async fn personal_storage_info(&self) -> Result<PersonalStorageInfo, String> {
        self.0
            .native()
            .map_err(|error| error.to_string())?
            .execute::<commands::PersonalStorageInformation>(&())
            .await
            .map_err(|error| error.to_string())
    }

    pub async fn personal_storage_reveal(&self) -> Result<(), String> {
        self.0
            .native()
            .map_err(|error| error.to_string())?
            .execute::<commands::PersonalStorageReveal>(&())
            .await
            .map_err(|error| error.to_string())
    }
}

pub async fn open() -> Result<DatabaseInfo, String> {
    shared()?.open().await
}
pub async fn query<T: DeserializeOwned>(sql: &str, parameters: Vec<Value>) -> Result<T, String> {
    shared()?.query(sql, parameters).await
}
pub async fn commit_history(session_id: &str, evidence: &str) -> Result<(), String> {
    shared()?.commit_history(session_id, evidence).await
}
pub async fn history_rows() -> Result<Vec<HistoryRow>, String> {
    shared()?.history_rows().await
}
pub async fn erase_history() -> Result<(), String> {
    shared()?.erase_history().await
}
pub async fn reset_personal_data() -> Result<(), String> {
    shared()?.reset_personal_data().await
}
pub async fn personal_storage_info() -> Result<PersonalStorageInfo, String> {
    shared()?.personal_storage_info().await
}
pub async fn personal_storage_reveal() -> Result<(), String> {
    shared()?.personal_storage_reveal().await
}

fn shared() -> Result<DatabaseService, String> {
    Ok(ServiceFactory::shared()
        .map_err(|e| e.to_string())?
        .database())
}
