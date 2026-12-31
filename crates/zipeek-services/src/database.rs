use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::BTreeSet;
use thiserror::Error;
#[cfg(target_arch = "wasm32")]
use zipeek_browser::storage::*;
use zipeek_core::material::*;
use zipeek_db::acquisition::AcquisitionOperation;
use zipeek_db::acquisition::MaterialAcquisition;
use zipeek_db::contracts::*;
use zipeek_db::dictionary::*;
use zipeek_db::learning::material_progress::MaterialProgressRefresh;
#[cfg(target_arch = "wasm32")]
use zipeek_db::learning::retention::HistoryPruneRequest;
use zipeek_db::learning::{
    analysis::AnalysisCheckpoint, queries::LearningQuery, simulation::SimulationWorkerEvent,
};
use zipeek_db::resource_settings::*;
use zipeek_db::sentence_bank::*;
#[cfg(target_arch = "wasm32")]
use zipeek_db::wasm::*;
use zipeek_db::word_sets::*;

use crate::{
    AppServices, RuntimeKind, ServiceError,
    tauri::{Command, commands},
};

pub use zipeek_db::contracts::DatabaseStorageInfo;

#[derive(Deserialize)]
struct ReferenceCheck {
    valid: bool,
}

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum PersonalDatabaseUnavailable {
    #[error("Personal storage is managed by the native host")]
    NativeManaged,
    #[error("Browser personal storage requires a document")]
    MissingDocument,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, PartialEq)]
pub(crate) enum PersonalDatabaseAvailability {
    Enabled(PersonalDatabase),
    Disabled(PersonalDatabaseUnavailable),
}

#[cfg(target_arch = "wasm32")]
impl PersonalDatabaseAvailability {
    pub fn new(window: &web_sys::Window, native: bool) -> Self {
        if native {
            return Self::Disabled(PersonalDatabaseUnavailable::NativeManaged);
        }
        let Some(document) = window.document() else {
            return Self::Disabled(PersonalDatabaseUnavailable::MissingDocument);
        };
        let navigator = window.navigator();
        let (storage, locks) = if window.is_secure_context() {
            (
                PrivateStorage::new(navigator.storage()),
                LockManager::from_navigator(&navigator).map(BrowserLockService::new),
            )
        } else {
            (
                Err(PrivateStorageError::Unavailable),
                Err(BrowserLockError::Unavailable),
            )
        };
        Self::Enabled(PersonalDatabase::new(document, storage, locks))
    }

    pub fn database(&self) -> Result<PersonalDatabase, PersonalDatabaseUnavailable> {
        match self {
            Self::Enabled(database) => Ok(database.clone()),
            Self::Disabled(reason) => Err(*reason),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DatabaseService(pub(crate) AppServices);

impl DatabaseService {
    pub fn runtime(&self) -> RuntimeKind {
        self.0.runtime()
    }

    #[cfg(target_arch = "wasm32")]
    pub fn personal_database(&self) -> Result<PersonalDatabase, PersonalDatabaseUnavailable> {
        self.0.personal_database.database()
    }

    #[cfg(target_arch = "wasm32")]
    fn personal_history(&self) -> Result<PersonalLearningHistory, ServiceError> {
        Ok(PersonalLearningHistory::new(self.personal_database()?))
    }

    pub async fn resource_settings(&self) -> Result<DatabaseResourceStatus, ServiceError> {
        Ok(self
            .0
            .native()?
            .execute::<commands::ReadDatabaseResources>(&())
            .await?)
    }

    pub async fn save_resource_settings(
        &self,
        settings: DatabaseResourceSettings,
    ) -> Result<DatabaseResourceStatus, ServiceError> {
        Ok(self
            .0
            .native()?
            .execute::<commands::WriteDatabaseResources>(&commands::SaveDatabaseResources {
                settings,
            })
            .await?)
    }

    pub async fn open(&self) -> Result<DatabaseInfo, ServiceError> {
        self.0
            .native()?
            .execute::<commands::DatabaseOpen>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn remove_dictionary_wal(&self) -> Result<String, ServiceError> {
        self.0
            .desktop_native()?
            .execute::<commands::RemoveDictionaryWal>(&commands::ResetConfirmation {
                confirmed: true,
            })
            .await
            .map_err(ServiceError::from)
    }

    #[cfg(debug_assertions)]
    pub async fn rebuild_fts(&self) -> Result<(), ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("database_rebuild_fts", &())
            .await?)
    }

    pub async fn query<T: DeserializeOwned>(
        &self,
        sql: &str,
        parameters: Vec<Value>,
    ) -> Result<T, ServiceError> {
        self.query_with_scope(sql, parameters, None).await
    }

    pub async fn query_with_scope<T: DeserializeOwned>(
        &self,
        sql: &str,
        parameters: Vec<Value>,
        scope: Option<DictionaryRequestIdentity>,
    ) -> Result<T, ServiceError> {
        let arguments = commands::DatabaseQuery {
            sql: sql.to_owned(),
            parameters,
            scope,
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

    pub async fn cancel_dictionary_query(
        &self,
        scope: DictionaryRequestIdentity,
    ) -> Result<(), ServiceError> {
        Ok(self
            .0
            .native()?
            .execute::<commands::CancelDictionaryQueryCommand>(&commands::CancelDictionaryQuery {
                scope,
            })
            .await?)
    }

    pub async fn import_simulation_batch(
        &self,
        rows: Vec<HistoryRow>,
        progress: impl FnMut(usize, usize) + 'static,
        diagnostic: impl FnMut(SimulationWorkerEvent) + 'static,
    ) -> Result<(), ServiceError> {
        #[cfg(target_arch = "wasm32")]
        if !self.runtime().uses_native_database() {
            return Ok(self
                .personal_history()?
                .import_simulation_batch(rows, progress, diagnostic)
                .await?);
        }
        drop(progress);
        drop(diagnostic);
        self.0
            .native()?
            .execute::<commands::ImportSimulationBatchCommand>(&commands::ImportSimulationBatch {
                rows,
            })
            .await
            .map_err(ServiceError::from)
    }

    pub async fn commit_history(
        &self,
        session_id: &str,
        evidence: &str,
    ) -> Result<(), ServiceError> {
        #[cfg(target_arch = "wasm32")]
        if !self.runtime().uses_native_database() {
            return Ok(self
                .personal_history()?
                .commit(session_id, evidence)
                .await?);
        }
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

    pub async fn learning_query(&self, query: LearningQuery) -> Result<Vec<Value>, ServiceError> {
        #[cfg(target_arch = "wasm32")]
        if !self.runtime().uses_native_database() {
            return Ok(self.personal_history()?.query(query).await?);
        }
        self.0
            .native()?
            .execute::<commands::LearningQueryCommand>(&commands::LearningQueryArguments { query })
            .await
            .map_err(ServiceError::from)
    }
    pub async fn refresh_material_progress(
        &self,
        refresh: MaterialProgressRefresh,
    ) -> Result<bool, ServiceError> {
        #[cfg(target_arch = "wasm32")]
        if !self.runtime().uses_native_database() {
            return Ok(self
                .personal_history()?
                .refresh_material_progress(refresh)
                .await?);
        }
        self.0
            .native()?
            .execute::<commands::RefreshMaterialProgress>(
                &commands::RefreshMaterialProgressArguments { refresh },
            )
            .await
            .map_err(ServiceError::from)
    }

    pub async fn save_analysis_checkpoints(
        &self,
        checkpoints: Vec<AnalysisCheckpoint>,
    ) -> Result<(), ServiceError> {
        #[cfg(target_arch = "wasm32")]
        if !self.runtime().uses_native_database() {
            return Ok(self
                .personal_history()?
                .save_analysis_checkpoints(checkpoints)
                .await?);
        }
        self.0
            .native()?
            .execute::<commands::SaveAnalysisCheckpoints>(
                &commands::SaveAnalysisCheckpointsArguments { checkpoints },
            )
            .await
            .map_err(ServiceError::from)
    }

    pub async fn history_rows(&self) -> Result<Vec<HistoryRow>, ServiceError> {
        self.0
            .native()?
            .execute::<commands::HistoryRows>(&())
            .await
            .map_err(ServiceError::from)
    }

    #[cfg(target_arch = "wasm32")]
    pub async fn prune_browser_history(
        &self,
        request: HistoryPruneRequest,
    ) -> Result<usize, ServiceError> {
        Ok(self.personal_history()?.prune_history(request).await?)
    }

    pub async fn erase_history(&self) -> Result<(), ServiceError> {
        #[cfg(target_arch = "wasm32")]
        if !self.runtime().uses_native_database() {
            return Ok(self.personal_history()?.erase().await?);
        }
        self.0
            .native()?
            .execute::<commands::HistoryErase>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn erase_learning_progress(&self) -> Result<(), ServiceError> {
        #[cfg(target_arch = "wasm32")]
        if !self.runtime().uses_native_database() {
            return Ok(self.personal_history()?.erase_progress().await?);
        }
        self.0
            .native()?
            .execute::<commands::LearningProgressErase>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn export_learning_database(&self) -> Result<Vec<u8>, ServiceError> {
        #[cfg(target_arch = "wasm32")]
        if !self.runtime().uses_native_database() {
            return Ok(self.personal_history()?.export_snapshot().await?);
        }
        self.0
            .native()?
            .execute::<commands::LearningDatabaseExport>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn read_word_sets(&self) -> Result<Option<Vec<UserWordSet>>, ServiceError> {
        #[cfg(target_arch = "wasm32")]
        if !self.runtime().uses_native_database() {
            return Ok(self.personal_history()?.word_sets().await?);
        }
        self.0
            .native()?
            .execute::<commands::ReadWordSets>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn replace_native_word_sets(
        &self,
        change: ReplaceWordSets,
    ) -> Result<(), ServiceError> {
        self.0
            .native()?
            .execute::<commands::ReplaceWordSetsCommand>(&commands::ReplaceWordSetsArguments {
                change,
            })
            .await
            .map_err(ServiceError::from)
    }

    pub async fn resolve_sentence_occurrences(
        &self,
        analysis: &mut SentenceAnalysis,
    ) -> Result<(), ServiceError> {
        if analysis.vocabulary.is_empty() {
            return Ok(());
        }
        let plan = occurrence_references(analysis);
        let rows: Vec<ResolvedOccurrenceReference> = self.query(&plan.sql, plan.parameters).await?;
        let mut positions = BTreeSet::new();
        let mut resolved = analysis.clone();
        for row in rows {
            if !positions.insert(row.position) {
                return Err(ServiceError::InvalidResponse(
                    "ambiguous lexical occurrence identity",
                ));
            }
            row.apply(&mut resolved)
                .map_err(|_| ServiceError::InvalidResponse("lexical occurrence resolution"))?;
        }
        *analysis = resolved;
        Ok(())
    }

    pub async fn dictionary_writing_profile(
        &self,
    ) -> Result<DictionaryWritingProfile, ServiceError> {
        let rows: Vec<DictionaryWritingProfileRow> =
            self.query(DICTIONARY_WRITING_PROFILE, Vec::new()).await?;
        let mut rows = rows.into_iter();
        let row = rows
            .next()
            .ok_or(ServiceError::InvalidResponse("dictionary writing registry"))?;
        if rows.next().is_some() {
            return Err(ServiceError::InvalidResponse("dictionary writing registry"));
        }
        row.profile()
            .map_err(|_| ServiceError::InvalidResponse("dictionary writing registry"))
    }

    pub async fn sentence_bank_query(
        &self,
        query: SentenceBankQuery,
    ) -> Result<SentenceBankResponse, ServiceError> {
        #[cfg(target_arch = "wasm32")]
        if !self.runtime().uses_native_database() {
            return Ok(PersonalSentenceBank::new(self.personal_database()?)
                .query(query)
                .await?);
        }
        self.0
            .native()?
            .execute::<commands::SentenceBankQueryCommand>(&commands::SentenceBankQueryArguments {
                query,
            })
            .await
            .map_err(ServiceError::from)
    }

    pub async fn sentence_bank_mutate(
        &self,
        change: SentenceBankMutation,
    ) -> Result<SentenceBankResponse, ServiceError> {
        if let Some((_, assessment)) = change.content() {
            let profile = self.dictionary_writing_profile().await?;
            change.validate_registry(&profile)?;
            if let Some(assessment) = assessment {
                let references = assessment
                    .analysis
                    .vocabulary
                    .iter()
                    .filter_map(|item| item.lexical_reference.as_ref())
                    .collect::<Vec<_>>();
                let plan = lexical_reference_check(&references);
                let rows: Vec<ReferenceCheck> = self.query(&plan.sql, plan.parameters).await?;
                if !matches!(rows.as_slice(), [row] if row.valid) {
                    return Err(ServiceError::InvalidResponse(
                        "canonical lexical reference ownership",
                    ));
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        if !self.runtime().uses_native_database() {
            return Ok(PersonalSentenceBank::new(self.personal_database()?)
                .mutate(change)
                .await?);
        }
        self.0
            .native()?
            .execute::<commands::SentenceBankMutationCommand>(
                &commands::SentenceBankMutationArguments { change },
            )
            .await
            .map_err(ServiceError::from)
    }

    pub async fn material_acquisitions(
        &self,
        operation: AcquisitionOperation,
    ) -> Result<Vec<MaterialAcquisition>, ServiceError> {
        #[cfg(target_arch = "wasm32")]
        if !self.runtime().uses_native_database() {
            return Ok(PersonalMaterialAcquisitions::new(self.personal_database()?)
                .execute(operation)
                .await?);
        }
        self.0
            .native()?
            .execute::<commands::MaterialAcquisitionsCommand>(
                &commands::MaterialAcquisitionsArguments { operation },
            )
            .await
            .map_err(ServiceError::from)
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

    pub async fn personal_storage_info(&self) -> Result<DatabaseStorageInfo, ServiceError> {
        self.0
            .native()?
            .execute::<commands::PersonalStorageInformation>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn dictionary_storage_info(&self) -> Result<DatabaseStorageInfo, ServiceError> {
        self.0
            .native()?
            .execute::<commands::DictionaryStorageInformation>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn dictionary_storage_reveal(&self) -> Result<(), ServiceError> {
        self.0
            .desktop_native()?
            .execute::<commands::DictionaryStorageReveal>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn personal_storage_reveal(&self) -> Result<(), ServiceError> {
        self.0
            .desktop_native()?
            .execute::<commands::PersonalStorageReveal>(&())
            .await
            .map_err(ServiceError::from)
    }
}
