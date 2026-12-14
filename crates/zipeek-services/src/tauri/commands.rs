use crate::file_export::ExportRequest;
use crate::file_export::QueryFileRequest;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use zipeek_db::acquisition::AcquisitionOperation;
use zipeek_db::resource_settings::{DatabaseResourceSettings, DatabaseResourceStatus};
use zipeek_db::contracts::{DictionaryRequestIdentity, DatabaseInfo, DatabaseStorageInfo, HistoryRow};
use zipeek_db::learning::analysis::AnalysisCheckpoint;
use zipeek_db::learning::material_progress::MaterialProgressRefresh;
use zipeek_db::learning::queries::LearningQuery;
use zipeek_db::sentence_bank::SentenceBankMutation;
use zipeek_db::sentence_bank::SentenceBankQuery;
use zipeek_db::word_sets::ReplaceWordSets;

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum ShutdownPhase {
    #[default]
    Idle,
    Closing,
    Failed,
}

pub trait Command {
    type Args: Serialize;
    type Output: DeserializeOwned;
    const NAME: &'static str;
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseQuery {
    pub sql: String,
    pub parameters: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<DictionaryRequestIdentity>,
}

#[derive(Serialize)]
pub struct CancelDictionaryQuery {
    pub scope: DictionaryRequestIdentity,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryCommit {
    pub session_id: String,
    pub evidence: String,
}

#[derive(Serialize)]
pub struct Service {
    pub service: String,
}

#[derive(Serialize)]
pub struct ResetConfirmation {
    pub confirmed: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ServiceFailureKind {
    Start,
    Stop,
    Exit,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ServiceFailure {
    pub kind: ServiceFailureKind,
    pub details: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStatus {
    pub service: String,
    pub label: String,
    pub phase: String,
    pub running: bool,
    pub healthy: bool,
    pub owned: bool,
    pub pid: Option<u32>,
    pub model_path: Option<String>,
    pub message: String,
    pub failure: Option<ServiceFailure>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrepareRoom {
    pub title: String,
    pub max_players: u8,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RoomStatus {
    pub room_id: Option<String>,
    pub title: Option<String>,
    pub max_players: Option<u8>,
    pub discoverable: bool,
    pub connected_players: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiscoveredRoom {
    pub room_id: String,
    pub title: String,
    pub max_players: u8,
    pub endpoint_id: String,
    pub addresses: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinRoom {
    pub room: DiscoveredRoom,
    pub display_name: String,
}

macro_rules! command {
    ($name:ident, $literal:literal, $args:ty, $response:ty) => {
        pub struct $name;
        impl Command for $name {
            type Args = $args;
            type Output = $response;
            const NAME: &'static str = $literal;
        }
    };
}

command!(
    MultiplayerPrepareRoom,
    "multiplayer_prepare_room",
    PrepareRoom,
    RoomStatus
);
command!(
    UpdateStatus,
    "update_status",
    (),
    crate::maintenance::UpdateStatus
);
command!(UpdateCheck, "update_check", (), ());
command!(UpdateDownload, "update_download", (), ());
command!(UpdateInstall, "update_install", (), ());
command!(
    ModelOverview,
    "model_overview",
    (),
    crate::maintenance::ModelOverview
);
command!(
    ModelDownload,
    "model_download",
    crate::maintenance::ModelId,
    ()
);
command!(ModelCancel, "model_cancel", crate::maintenance::ModelId, ());
command!(ModelSelect, "model_select", crate::maintenance::ModelId, ());
command!(
    ModelChooseExisting,
    "model_choose_existing",
    crate::maintenance::ChooseModel,
    ()
);
command!(
    MultiplayerCloseRoom,
    "multiplayer_close_room",
    (),
    RoomStatus
);
command!(
    MultiplayerRoomStatus,
    "multiplayer_room_status",
    (),
    RoomStatus
);
command!(
    MultiplayerDiscoverRooms,
    "multiplayer_discover_rooms",
    (),
    Vec<DiscoveredRoom>
);
command!(
    MultiplayerJoinRoom,
    "multiplayer_join_room",
    JoinRoom,
    RoomStatus
);
command!(AiComplete, "ai_complete", Value, String);
command!(AiModels, "ai_models", Value, Vec<String>);
command!(AiProbe, "ai_probe", Value, crate::ai::AiHealthReport);
command!(RevealAiModel, "reveal_ai_model", (), ());
command!(ImageHealth, "image_health", Value, String);
command!(ImageGenerate, "image_generate", Value, Value);
command!(Load, "load", (), ());
command!(DatabaseOpen, "database_open", (), DatabaseInfo);

#[derive(Serialize)]
pub struct SaveDatabaseResources {
    pub settings: DatabaseResourceSettings,
}

command!(ReadDatabaseResources, "database_resource_settings", (), DatabaseResourceStatus);
command!(WriteDatabaseResources, "save_database_resource_settings", SaveDatabaseResources, DatabaseResourceStatus);
command!(RemoveDictionaryWal, "dictionary_wal_remove", ResetConfirmation, String);
command!(DatabaseQueryCommand, "database_query", DatabaseQuery, Value);
command!(CancelDictionaryQueryCommand, "database_cancel_dictionary_query", CancelDictionaryQuery, ());
command!(HistoryCommitCommand, "history_commit", HistoryCommit, ());
#[derive(Serialize)]
pub struct ImportSimulationBatch {
    pub rows: Vec<HistoryRow>,
}
command!(
    ImportSimulationBatchCommand,
    "import_simulation_batch",
    ImportSimulationBatch,
    ()
);
command!(
    LearningQueryCommand,
    "learning_query",
    LearningQueryArguments,
    Vec<Value>
);
#[derive(Serialize)]
pub struct SaveAnalysisCheckpointsArguments {
    pub checkpoints: Vec<AnalysisCheckpoint>,
}
command!(
    SaveAnalysisCheckpoints,
    "save_analysis_checkpoints",
    SaveAnalysisCheckpointsArguments,
    ()
);
#[derive(Serialize)]
pub struct RefreshMaterialProgressArguments {
    pub refresh: MaterialProgressRefresh,
}
command!(
    RefreshMaterialProgress,
    "refresh_material_progress",
    RefreshMaterialProgressArguments,
    bool
);
command!(HistoryRows, "history_rows", (), Vec<HistoryRow>);
command!(HistoryErase, "history_erase", (), ());
command!(LearningProgressErase, "learning_progress_erase", (), ());
#[derive(Serialize)]
pub struct ReplaceWordSetsArguments {
    pub change: ReplaceWordSets,
}
command!(
    ReadWordSets,
    "read_word_sets",
    (),
    Option<Vec<zipeek_db::word_sets::UserWordSet>>
);
command!(
    ReplaceWordSetsCommand,
    "replace_word_sets",
    ReplaceWordSetsArguments,
    ()
);
#[derive(Serialize)]
pub struct SentenceBankQueryArguments {
    pub query: SentenceBankQuery,
}
#[derive(Serialize)]
pub struct SentenceBankMutationArguments {
    pub change: SentenceBankMutation,
}
command!(
    SentenceBankQueryCommand,
    "sentence_bank_query",
    SentenceBankQueryArguments,
    zipeek_db::sentence_bank::SentenceBankResponse
);
command!(
    SentenceBankMutationCommand,
    "sentence_bank_mutate",
    SentenceBankMutationArguments,
    ()
);
command!(
    LearningDatabaseExport,
    "learning_database_export",
    (),
    Vec<u8>
);
command!(
    ResetPersonalData,
    "personal_data_reset",
    ResetConfirmation,
    ()
);
command!(
    PersonalStorageInformation,
    "personal_storage_info",
    (),
    DatabaseStorageInfo
);
command!(PersonalStorageReveal, "personal_storage_reveal", (), ());
command!(
    DictionaryStorageInformation,
    "dictionary_storage_info",
    (),
    DatabaseStorageInfo
);
command!(DictionaryStorageReveal, "dictionary_storage_reveal", (), ());
command!(ShutdownStatus, "shutdown_status", (), ShutdownPhase);
command!(ShutdownForceExit, "shutdown_force_exit", (), ());
command!(StartService, "start_service", Service, ServiceStatus);
command!(StopService, "stop_service", Service, ServiceStatus);
command!(
    ServiceStatusCommand,
    "service_status",
    Service,
    ServiceStatus
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_command_names_match_desktop_contracts() {
        assert_eq!(AiComplete::NAME, "ai_complete");
        assert_eq!(AiModels::NAME, "ai_models");
        assert_eq!(ImageHealth::NAME, "image_health");
        assert_eq!(ImageGenerate::NAME, "image_generate");
        assert_eq!(DatabaseOpen::NAME, "database_open");
        assert_eq!(DatabaseQueryCommand::NAME, "database_query");
        assert_eq!(HistoryCommitCommand::NAME, "history_commit");
        assert_eq!(HistoryRows::NAME, "history_rows");
        assert_eq!(HistoryErase::NAME, "history_erase");
        assert_eq!(ResetPersonalData::NAME, "personal_data_reset");
        assert_eq!(PersonalStorageInformation::NAME, "personal_storage_info");
        assert_eq!(PersonalStorageReveal::NAME, "personal_storage_reveal");
        assert_eq!(
            DictionaryStorageInformation::NAME,
            "dictionary_storage_info"
        );
        assert_eq!(DictionaryStorageReveal::NAME, "dictionary_storage_reveal");
        assert_eq!(StartService::NAME, "start_service");
        assert_eq!(StopService::NAME, "stop_service");
        assert_eq!(ServiceStatusCommand::NAME, "service_status");
    }

    #[test]
    fn history_arguments_use_tauri_camel_case() {
        let args = HistoryCommit {
            session_id: "session-1".into(),
            evidence: "assessed".into(),
        };
        assert_eq!(
            serde_json::to_value(args).expect("request"),
            serde_json::json!({"sessionId":"session-1","evidence":"assessed"})
        );
    }

    #[test]
    fn database_query_arguments_preserve_arrays() {
        let args = DatabaseQuery {
            sql: "select ?".into(),
            parameters: vec![serde_json::json!("æœ‹å‹")],
            scope: None,
        };
        assert_eq!(
            serde_json::to_value(args).expect("request"),
            serde_json::json!({"sql":"select ?","parameters":["æœ‹å‹"]})
        );
    }

    #[test]
    fn browse_identity_is_shared_by_query_and_cancellation_commands() {
        let scope = DictionaryRequestIdentity {
            scope: "00000000-0000-0000-0000-000000000001".into(),
            generation: 9,
        };
        let query = DatabaseQuery { sql: "SELECT 1".into(), parameters: vec![], scope: Some(scope.clone()) };
        let cancel = CancelDictionaryQuery { scope };
        let query = serde_json::to_value(query).unwrap();
        let cancel = serde_json::to_value(cancel).unwrap();
        assert_eq!(query["scope"], cancel["scope"]);
        assert_eq!(cancel["scope"]["generation"], 9);
        assert_eq!(CancelDictionaryQueryCommand::NAME, "database_cancel_dictionary_query");
    }

    #[test]
    fn personal_storage_response_is_camel_case() {
        let info: DatabaseStorageInfo = serde_json::from_value(serde_json::json!({
            "path":"C:/data/zipeek-personal.duckdb", "exists":true, "sizeBytes":4096,
            "walSizeBytes":0, "writable":true, "modifiedUnixSeconds":123
        }))
        .expect("response");
        assert_eq!(info.size_bytes, Some(4096));
        assert_eq!(info.wal_size_bytes, Some(0));
        assert!(info.writable);
        assert_eq!(info.modified_unix_seconds, Some(123));
    }
}

#[derive(serde::Serialize)]
pub struct LearningQueryArguments {
    pub query: LearningQuery,
}

#[derive(Serialize)]
pub struct ExportFileArgs {
    pub request: ExportRequest,
}

#[derive(Serialize)]
pub struct RevealExportArgs {
    pub path: String,
}

command!(
    ExportFile,
    "export_file",
    ExportFileArgs,
    crate::file_export::ExportReceipt
);
command!(RevealExport, "reveal_export", RevealExportArgs, ());

#[derive(Serialize)]
pub struct ExportDictionaryQueryArgs {
    pub request: QueryFileRequest,
}
command!(
    ExportDictionaryQuery,
    "export_dictionary_query",
    ExportDictionaryQueryArgs,
    crate::file_export::ExportReceipt
);

#[derive(Serialize)]
pub struct MaterialAcquisitionsArguments {
    pub operation: AcquisitionOperation,
}
command!(
    MaterialAcquisitionsCommand,
    "material_acquisitions",
    MaterialAcquisitionsArguments,
    Vec<zipeek_db::acquisition::MaterialAcquisition>
);
