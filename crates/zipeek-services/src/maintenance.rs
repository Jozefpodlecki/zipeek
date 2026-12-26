use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{AppServices, ServiceError, tauri::commands};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UpdatePhase {
    Unconfigured,
    Idle,
    Checking,
    Current,
    Available,
    Downloading,
    Verifying,
    Ready,
    Preparing,
    Installing,
    Failed,
}

impl UpdatePhase {
    pub fn busy(self) -> bool {
        matches!(
            self,
            Self::Checking
                | Self::Downloading
                | Self::Verifying
                | Self::Preparing
                | Self::Installing
        )
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UpdateFailureStage {
    Manifest,
    Download,
    Verification,
    Preparation,
    Installation,
    Unknown,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UpdateFailureKind {
    Configuration,
    Connection,
    Timeout,
    HttpResponse,
    Authentication,
    InvalidMetadata,
    UnsupportedPlatform,
    ManifestUnavailable,
    Signature,
    Transport,
    Other,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct UpdateStatus {
    pub phase: UpdatePhase,
    pub current: String,
    pub version: Option<String>,
    pub notes: Option<String>,
    pub received: u64,
    pub total: Option<u64>,
    pub error: Option<String>,
    #[serde(default)]
    pub failure_stage: Option<UpdateFailureStage>,
    #[serde(default)]
    pub failure_kind: Option<UpdateFailureKind>,
    #[serde(default)]
    pub http_status: Option<u16>,
    #[serde(default)]
    pub server_origin: Option<String>,
    pub ready: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ModelSlot {
    Ai,
    Image,
    Tts,
    Stt,
}

impl ModelSlot {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ai => "Local AI model",
            Self::Image => "Image model",
            Self::Tts => "Text to speech model",
            Self::Stt => "Speech recognition and Live STT model",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DownloadPhase {
    Missing,
    Downloading,
    Verifying,
    Installed,
    Cancelled,
    Failed,
}

impl DownloadPhase {
    pub fn busy(self) -> bool {
        matches!(self, Self::Downloading | Self::Verifying)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct DownloadStatus {
    pub phase: DownloadPhase,
    pub received: u64,
    pub total: u64,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ModelView {
    pub id: String,
    pub name: String,
    pub slot: ModelSlot,
    pub source: String,
    pub license: String,
    pub license_url: String,
    pub hardware: String,
    pub selected: bool,
    pub status: DownloadStatus,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ModelOrigin {
    Managed,
    External,
    EnvironmentVariable,
    DefaultDirectory,
}

impl ModelOrigin {
    pub fn label(self) -> &'static str {
        match self {
            Self::Managed => "Managed model",
            Self::External => "External model",
            Self::EnvironmentVariable => "ZIPEEK_AI_MODEL_PATH",
            Self::DefaultDirectory => "Default model directory",
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum AiModelResolution {
    Detected { path: String, origin: ModelOrigin },
    Missing,
    Invalid { message: String },
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ModelOverview {
    pub ai_resolution: AiModelResolution,
    pub packs: Vec<ModelView>,
    pub selections: HashMap<ModelSlot, String>,
    #[serde(default)]
    pub local_speech: Vec<LocalSpeechModel>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct LocalSpeechModel {
    pub id: String,
    pub name: String,
    pub slot: ModelSlot,
    pub path: String,
    pub error: Option<String>,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MaintenanceAction {
    Check,
    DownloadUpdate,
    InstallUpdate,
    DownloadModel(String),
    CancelModel(String),
    SelectModel(String),
    ApplySpeechModels,
    ChooseExisting(ModelSlot),
}

#[derive(Serialize)]
pub struct ModelId {
    pub id: String,
}

#[derive(Serialize)]
pub struct ChooseModel {
    pub slot: ModelSlot,
}

#[derive(Clone, PartialEq)]
pub struct MaintenanceService(pub(crate) AppServices);

impl MaintenanceService {
    pub async fn update_status(&self) -> Result<UpdateStatus, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .execute::<commands::UpdateStatus>(&())
            .await?)
    }

    pub async fn models(&self) -> Result<ModelOverview, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .execute::<commands::ModelOverview>(&())
            .await?)
    }

    pub async fn reveal_speech_cache(&self) -> Result<(), ServiceError> {
        self.0
            .desktop_native()?
            .execute::<commands::RevealSpeechCache>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn reveal_ai_model(&self) -> Result<(), ServiceError> {
        self.0
            .desktop_native()?
            .execute::<commands::RevealAiModel>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn act(&self, action: MaintenanceAction) -> Result<(), ServiceError> {
        let native = self.0.desktop_native()?;
        match action {
            MaintenanceAction::Check => native.execute::<commands::UpdateCheck>(&()).await?,
            MaintenanceAction::DownloadUpdate => {
                native.execute::<commands::UpdateDownload>(&()).await?
            }
            MaintenanceAction::InstallUpdate => {
                native.execute::<commands::UpdateInstall>(&()).await?
            }
            MaintenanceAction::DownloadModel(id) => {
                native
                    .execute::<commands::ModelDownload>(&ModelId { id })
                    .await?
            }
            MaintenanceAction::CancelModel(id) => {
                native
                    .execute::<commands::ModelCancel>(&ModelId { id })
                    .await?
            }
            MaintenanceAction::ApplySpeechModels => {
                native.execute::<commands::ApplySpeechModels>(&()).await?
            }
            MaintenanceAction::SelectModel(id) => {
                native
                    .execute::<commands::ModelSelect>(&ModelId { id })
                    .await?
            }
            MaintenanceAction::ChooseExisting(slot) => {
                native
                    .execute::<commands::ModelChooseExisting>(&ChooseModel { slot })
                    .await?
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshots_reject_unknown_phases_and_preserve_retry_readiness() {
        let mut value = serde_json::json!({"phase":"failed","current":"0.1.0","version":"0.2.0","notes":null,"received":100,"total":100,"error":"cleanup failed","ready":true});
        let status: UpdateStatus = serde_json::from_value(value.clone()).unwrap();
        assert!(status.ready);
        assert!(!status.phase.busy());
        value["phase"] = serde_json::json!("unexpected");
        assert!(serde_json::from_value::<UpdateStatus>(value).is_err());
    }

    #[test]
    fn service_slots_and_cancelled_downloads_have_explicit_identity() {
        let slot: ModelSlot = serde_json::from_str("\"stt\"").unwrap();
        assert_eq!(slot, ModelSlot::Stt);
        assert!(slot.label().contains("Live STT"));
        assert!(!DownloadPhase::Cancelled.busy());
        assert!(DownloadPhase::Verifying.busy());
        assert_eq!(
            serde_json::to_value(ChooseModel { slot }).unwrap(),
            serde_json::json!({"slot":"stt"})
        );
    }
}
