use serde_json::Value;
use tauri::{State, command};
use zipeek_db::acquisition::AcquisitionOperation;
use zipeek_db::acquisition::MaterialAcquisition;
use zipeek_db::learning::analysis::AnalysisCheckpoint;
use zipeek_db::learning::material_progress::MaterialProgressRefresh;
use zipeek_db::learning::queries::LearningQuery;
use zipeek_db::sentence_bank::SentenceBankMutation;
use zipeek_db::sentence_bank::SentenceBankQuery;
use zipeek_db::sentence_bank::SentenceBankResponse;
use zipeek_db::word_sets::ReplaceWordSets;
use zipeek_db::word_sets::UserWordSet;
use zipeek_native::downloads::NativeDownloads;

use super::error::CommandError;
use zipeek_db::contracts::{DatabaseInfo, DatabaseStorageInfo, HistoryRow};
use zipeek_native::database::{DatabaseError, NativeDatabase};

#[command]
pub async fn database_open(state: State<'_, NativeDatabase>) -> Result<DatabaseInfo, CommandError> {
    Ok(state.open().await?)
}

#[command]
pub async fn database_query(
    sql: String,
    parameters: Vec<Value>,
    state: State<'_, NativeDatabase>,
) -> Result<Vec<Value>, CommandError> {
    Ok(state.query(sql, parameters).await?)
}

#[command]
pub async fn import_simulation_batch(
    rows: Vec<HistoryRow>,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    Ok(state.import_simulation_batch(rows).await?)
}

#[command]
pub async fn history_commit(
    session_id: String,
    evidence: String,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    Ok(state.commit_history(session_id, evidence).await?)
}

#[command]
pub async fn history_rows(
    state: State<'_, NativeDatabase>,
) -> Result<Vec<HistoryRow>, CommandError> {
    Ok(state.history_rows().await?)
}

#[command]
pub async fn history_erase(state: State<'_, NativeDatabase>) -> Result<(), CommandError> {
    Ok(state.erase_history().await?)
}

#[command]
pub async fn learning_progress_erase(state: State<'_, NativeDatabase>) -> Result<(), CommandError> {
    Ok(state.erase_learning_progress().await?)
}

#[command]
pub async fn learning_database_export(
    state: State<'_, NativeDatabase>,
) -> Result<Vec<u8>, CommandError> {
    Ok(state.export_learning_database().await?)
}

#[command]
pub async fn personal_data_reset(
    confirmed: bool,
    state: State<'_, NativeDatabase>,
    downloads: State<'_, NativeDownloads>,
) -> Result<(), CommandError> {
    if !confirmed {
        return Err(DatabaseError::Operation("Reset must be explicitly confirmed".into()).into());
    }
    let downloads = downloads.inner().clone();
    let _operation = tauri::async_runtime::spawn_blocking(move || downloads.reset_preferences())
        .await
        .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
        .map_err(|error| DatabaseError::Operation(error.to_string()))?;
    Ok(state.reset_personal_data().await?)
}

#[command]
pub fn personal_storage_info(
    state: State<'_, NativeDatabase>,
) -> Result<DatabaseStorageInfo, CommandError> {
    Ok(state.personal_storage_info()?)
}

#[command]
pub fn personal_storage_reveal(state: State<'_, NativeDatabase>) -> Result<(), CommandError> {
    Ok(state.reveal_personal_storage()?)
}
#[command]
pub async fn dictionary_storage_info(
    state: State<'_, NativeDatabase>,
) -> Result<DatabaseStorageInfo, CommandError> {
    Ok(state.dictionary_storage_info().await?)
}

#[command]
pub async fn dictionary_storage_reveal(
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    Ok(state.reveal_dictionary_storage().await?)
}

#[command]
pub async fn learning_query(
    query: LearningQuery,
    state: State<'_, NativeDatabase>,
) -> Result<Vec<Value>, CommandError> {
    Ok(state.learning_query(query).await?)
}

#[command]
pub async fn refresh_material_progress(
    refresh: MaterialProgressRefresh,
    state: State<'_, NativeDatabase>,
) -> Result<bool, CommandError> {
    Ok(state.refresh_material_progress(refresh).await?)
}

#[command]
pub async fn save_analysis_checkpoints(
    checkpoints: Vec<AnalysisCheckpoint>,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    Ok(state.save_analysis_checkpoints(checkpoints).await?)
}

#[command]
pub async fn read_word_sets(
    state: State<'_, NativeDatabase>,
) -> Result<Option<Vec<UserWordSet>>, CommandError> {
    Ok(state.read_word_sets().await?)
}

#[command]
pub async fn replace_word_sets(
    change: ReplaceWordSets,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    Ok(state.replace_word_sets(change).await?)
}

#[command]
pub async fn sentence_bank_query(
    query: SentenceBankQuery,
    state: State<'_, NativeDatabase>,
) -> Result<SentenceBankResponse, CommandError> {
    Ok(state.sentence_bank_query(query).await?)
}

#[command]
pub async fn sentence_bank_mutate(
    change: SentenceBankMutation,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    Ok(state.sentence_bank_mutate(change).await?)
}

#[cfg(debug_assertions)]
#[command]
pub async fn database_rebuild_fts(state: State<'_, NativeDatabase>) -> Result<(), CommandError> {
    Ok(state.rebuild_fts().await?)
}

#[tauri::command]
pub async fn material_acquisitions(
    operation: AcquisitionOperation,
    state: State<'_, NativeDatabase>,
) -> Result<Vec<MaterialAcquisition>, CommandError> {
    Ok(state.material_acquisitions(operation).await?)
}
