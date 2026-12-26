use serde_json::Value;
use tauri::{AppHandle, Manager, State, async_runtime::spawn_blocking, command};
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
#[cfg(desktop)]
use zipeek_native::downloads::NativeDownloads;

use super::error::CommandError;
use zipeek_db::contracts::*;
use zipeek_native::database::*;

#[command]
pub async fn database_open(
    _app: AppHandle,
    state: State<'_, NativeDatabase>,
) -> Result<DatabaseInfo, CommandError> {
    #[cfg(desktop)]
    let _access = _app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    #[cfg(target_os = "android")]
    crate::android::prepare_dictionary(_app).await?;
    Ok(state.open().await?)
}

#[cfg(desktop)]
#[command]
pub async fn dictionary_wal_remove(
    app: AppHandle,
    confirmed: bool,
    state: State<'_, NativeDatabase>,
) -> Result<String, CommandError> {
    if !confirmed {
        return Err(
            DatabaseError::Operation("WAL recovery must be explicitly confirmed".into()).into(),
        );
    }
    #[cfg(desktop)]
    let maintenance = app
        .state::<crate::windows::ApplicationWindows>()
        .maintain("dictionary wal remove")
        .await
        .map_err(DatabaseError::Operation)?;
    let result: Result<String, CommandError> = async {
        let removed = state.remove_dictionary_wal().await?;
        tracing::warn!(path = %removed, "Removed mismatched dictionary WAL");
        Ok(removed)
    }
    .await;
    match result {
        Ok(value) => {
            #[cfg(desktop)]
            maintenance.finish();
            Ok(value)
        }
        Err(error) => {
            #[cfg(desktop)]
            maintenance.fail(&error.to_string());
            Err(error)
        }
    }
}

#[command]
pub async fn database_query(
    app: AppHandle,
    sql: String,
    parameters: Vec<Value>,
    scope: Option<DictionaryRequestIdentity>,
    state: State<'_, NativeDatabase>,
) -> Result<Vec<Value>, CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    Ok(match scope {
        Some(identity) => state.interactive_query(sql, parameters, identity).await?,
        None => state.query(sql, parameters).await?,
    })
}

#[command]
pub fn database_cancel_dictionary_query(
    scope: DictionaryRequestIdentity,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    // This command must not enter the blocked database worker's FIFO.
    Ok(state.cancel_dictionary_query(&scope)?)
}

#[command]
pub async fn import_simulation_batch(
    app: AppHandle,
    rows: Vec<HistoryRow>,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    let result = state.import_simulation_batch(rows).await?;
    #[cfg(desktop)]
    app.state::<crate::windows::ApplicationWindows>()
        .invalidate("learning");
    Ok(result)
}

#[command]
pub async fn history_commit(
    app: AppHandle,
    session_id: String,
    evidence: String,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    let result = state.commit_history(session_id, evidence).await?;
    #[cfg(desktop)]
    app.state::<crate::windows::ApplicationWindows>()
        .invalidate("learning");
    Ok(result)
}

#[command]
pub async fn history_rows(
    app: AppHandle,
    state: State<'_, NativeDatabase>,
) -> Result<Vec<HistoryRow>, CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    Ok(state.history_rows().await?)
}

#[command]
pub async fn history_erase(
    app: AppHandle,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    #[cfg(desktop)]
    let maintenance = app
        .state::<crate::windows::ApplicationWindows>()
        .maintain("history erase")
        .await
        .map_err(DatabaseError::Operation)?;
    let result: Result<(), CommandError> = async {
        state.erase_history().await?;
        Ok(())
    }
    .await;
    match result {
        Ok(value) => {
            #[cfg(desktop)]
            maintenance.finish();
            Ok(value)
        }
        Err(error) => {
            #[cfg(desktop)]
            maintenance.fail(&error.to_string());
            Err(error)
        }
    }
}

#[command]
pub async fn learning_progress_erase(
    app: AppHandle,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    #[cfg(desktop)]
    let maintenance = app
        .state::<crate::windows::ApplicationWindows>()
        .maintain("learning progress erase")
        .await
        .map_err(DatabaseError::Operation)?;
    let result: Result<(), CommandError> = async {
        state.erase_learning_progress().await?;
        Ok(())
    }
    .await;
    match result {
        Ok(value) => {
            #[cfg(desktop)]
            maintenance.finish();
            Ok(value)
        }
        Err(error) => {
            #[cfg(desktop)]
            maintenance.fail(&error.to_string());
            Err(error)
        }
    }
}

#[command]
pub async fn learning_database_export(
    app: AppHandle,
    state: State<'_, NativeDatabase>,
) -> Result<Vec<u8>, CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    Ok(state.export_learning_database().await?)
}

#[command]
pub async fn personal_data_reset(
    confirmed: bool,
    state: State<'_, NativeDatabase>,
    _app: AppHandle,
) -> Result<(), CommandError> {
    if !confirmed {
        return Err(DatabaseError::Operation("Reset must be explicitly confirmed".into()).into());
    }
    #[cfg(desktop)]
    let maintenance = _app
        .state::<crate::windows::ApplicationWindows>()
        .maintain("personal data reset")
        .await
        .map_err(DatabaseError::Operation)?;
    let result: Result<(), CommandError> = async {
        #[cfg(desktop)]
        {
            let downloads = _app.state::<NativeDownloads>().inner().clone();
            let _operation =
                tauri::async_runtime::spawn_blocking(move || downloads.reset_preferences())
                    .await
                    .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
                    .map_err(|error| DatabaseError::Operation(error.to_string()))?;
        }
        state.reset_personal_data().await?;
        let preference_app = _app.clone();
        spawn_blocking(move || {
            let preferences =
                preference_app.state::<zipeek_native::preferences::NativePreferences>();
            let before = preferences.read()?;
            let mut defaults = zipeek_application::preferences::Preferences::default();
            defaults.primary_geometry = before.preferences.primary_geometry.clone();
            let changes =
                zipeek_application::preferences::preference_changes(&before.preferences, &defaults)
                    .map_err(|error| error.to_string())?;
            let commit = preferences.update(&changes)?;
            if let Some(error) = commit.error {
                return Err(error);
            }
            if commit.changed {
                use tauri::Emitter;
                preference_app
                    .emit("zipeek-preferences-changed", commit.snapshot.revision)
                    .map_err(|error| error.to_string())?;
            }
            Ok::<(), String>(())
        })
        .await
        .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
        .map_err(DatabaseError::Operation)?;
        spawn_blocking(move || _app.state::<ResourceSettingsStore>().restore_defaults())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(DatabaseError::from)?;
        Ok(())
    }
    .await;
    match result {
        Ok(value) => {
            #[cfg(desktop)]
            maintenance.finish();
            Ok(value)
        }
        Err(error) => {
            #[cfg(desktop)]
            maintenance.fail(&error.to_string());
            Err(error)
        }
    }
}

#[command]
pub fn personal_storage_info(
    state: State<'_, NativeDatabase>,
) -> Result<DatabaseStorageInfo, CommandError> {
    Ok(state.personal_storage_info()?)
}

#[cfg(desktop)]
#[command]
pub fn personal_storage_reveal(state: State<'_, NativeDatabase>) -> Result<(), CommandError> {
    Ok(state.reveal_personal_storage()?)
}
#[command]
pub async fn dictionary_storage_info(
    app: AppHandle,
    state: State<'_, NativeDatabase>,
) -> Result<DatabaseStorageInfo, CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    Ok(state.dictionary_storage_info().await?)
}

#[cfg(desktop)]
#[command]
pub async fn dictionary_storage_reveal(
    app: AppHandle,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    Ok(state.reveal_dictionary_storage().await?)
}

#[command]
pub async fn learning_query(
    app: AppHandle,
    query: LearningQuery,
    state: State<'_, NativeDatabase>,
) -> Result<Vec<Value>, CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    Ok(state.learning_query(query).await?)
}

#[command]
pub async fn refresh_material_progress(
    app: AppHandle,
    refresh: MaterialProgressRefresh,
    state: State<'_, NativeDatabase>,
) -> Result<bool, CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    let result = state.refresh_material_progress(refresh).await?;
    #[cfg(desktop)]
    app.state::<crate::windows::ApplicationWindows>()
        .invalidate("learning");
    Ok(result)
}

#[command]
pub async fn save_analysis_checkpoints(
    app: AppHandle,
    checkpoints: Vec<AnalysisCheckpoint>,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    let result = state.save_analysis_checkpoints(checkpoints).await?;
    #[cfg(desktop)]
    app.state::<crate::windows::ApplicationWindows>()
        .invalidate("learning");
    Ok(result)
}

#[command]
pub async fn read_word_sets(
    app: AppHandle,
    state: State<'_, NativeDatabase>,
) -> Result<Option<Vec<UserWordSet>>, CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    Ok(state.read_word_sets().await?)
}

#[command]
pub async fn replace_word_sets(
    app: AppHandle,
    change: ReplaceWordSets,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    let result = state.replace_word_sets(change).await?;
    #[cfg(desktop)]
    app.state::<crate::windows::ApplicationWindows>()
        .invalidate("word_sets");
    Ok(result)
}

#[command]
pub async fn sentence_bank_query(
    app: AppHandle,
    query: SentenceBankQuery,
    state: State<'_, NativeDatabase>,
) -> Result<SentenceBankResponse, CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    Ok(state.sentence_bank_query(query).await?)
}

#[command]
pub async fn sentence_bank_mutate(
    app: AppHandle,
    change: SentenceBankMutation,
    state: State<'_, NativeDatabase>,
) -> Result<SentenceBankResponse, CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    let result = state.sentence_bank_mutate(change).await?;
    #[cfg(desktop)]
    app.state::<crate::windows::ApplicationWindows>()
        .invalidate("sentence_bank");
    Ok(result)
}

#[cfg(all(desktop, debug_assertions))]
#[command]
pub async fn database_rebuild_fts(
    app: AppHandle,
    state: State<'_, NativeDatabase>,
) -> Result<(), CommandError> {
    #[cfg(desktop)]
    let maintenance = app
        .state::<crate::windows::ApplicationWindows>()
        .maintain("database rebuild fts")
        .await
        .map_err(DatabaseError::Operation)?;
    let result: Result<(), CommandError> = async {
        state.rebuild_fts().await?;
        Ok(())
    }
    .await;
    match result {
        Ok(value) => {
            #[cfg(desktop)]
            maintenance.finish();
            Ok(value)
        }
        Err(error) => {
            #[cfg(desktop)]
            maintenance.fail(&error.to_string());
            Err(error)
        }
    }
}

#[tauri::command]
pub async fn material_acquisitions(
    app: AppHandle,
    operation: AcquisitionOperation,
    state: State<'_, NativeDatabase>,
) -> Result<Vec<MaterialAcquisition>, CommandError> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await
        .map_err(DatabaseError::Operation)?;

    let result = state.material_acquisitions(operation).await?;
    #[cfg(desktop)]
    app.state::<crate::windows::ApplicationWindows>()
        .invalidate("learning");
    Ok(result)
}
