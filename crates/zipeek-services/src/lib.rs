#[cfg(all(feature = "speech", target_arch = "wasm32"))]
mod audio;
#[cfg(feature = "image-generation")]
use image_generation::VocabularyImageCache;
#[cfg(feature = "image-generation")]
use std::cell::RefCell;
use std::{fmt, rc::Rc};
use web_sys::Window;
#[cfg(feature = "image-generation")]
use zipeek_application::operations::RequestScope;
use zipeek_db::sentence_bank::SentenceBankError;
#[cfg(target_arch = "wasm32")]
use zipeek_db::wasm::DbError;

pub mod ai;
pub mod database;
#[cfg(debug_assertions)]
pub mod diagnostic_logs;
pub mod file_export;
pub mod image;
pub mod lifecycle;
pub mod maintenance;
pub mod multiplayer;
pub mod process;
pub mod remote_speech;
#[cfg(debug_assertions)]
pub mod refinement;
mod tauri;
pub mod window;

use tauri::TauriClient;
pub use tauri::{TauriError, message};

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("Desktop service capability is unavailable in this runtime")]
    Unavailable,
    #[error("Desktop service operation failed: {0}")]
    Native(#[from] TauriError),
    #[error(transparent)]
    PersonalDatabaseUnavailable(#[from] database::PersonalDatabaseUnavailable),
    #[cfg(target_arch = "wasm32")]
    #[error(transparent)]
    BrowserDatabase(#[from] DbError),
    #[error("Desktop service returned an invalid {0} response")]
    InvalidResponse(&'static str),
    #[error(transparent)]
    SentenceBank(#[from] SentenceBankError),
    #[error("Image server returned an invalid persistent identifier")]
    InvalidImageId,
}

pub use zipeek_application::runtime::RuntimeKind;

#[derive(Clone)]
pub struct AppServices {
    runtime: RuntimeKind,
    native: Option<Rc<TauriClient>>,
    #[cfg(feature = "image-generation")]
    contextual_image_scope: RequestScope,
    #[cfg(feature = "image-generation")]
    vocabulary_images: Rc<RefCell<VocabularyImageCache>>,
    #[cfg(target_arch = "wasm32")]
    personal_database: database::PersonalDatabaseAvailability,
}

impl PartialEq for AppServices {
    fn eq(&self, other: &Self) -> bool {
        #[cfg(target_arch = "wasm32")]
        if self.personal_database != other.personal_database {
            return false;
        }
        self.runtime == other.runtime
            && match (&self.native, &other.native) {
                (Some(left), Some(right)) => Rc::ptr_eq(left, right),
                (None, None) => true,
                _ => false,
            }
    }
}

impl fmt::Debug for AppServices {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AppServices")
            .field("runtime", &self.runtime)
            .finish_non_exhaustive()
    }
}

pub struct ServiceFactory;

impl ServiceFactory {
    fn detect(window: &Window) -> Result<(RuntimeKind, Option<Rc<TauriClient>>), TauriError> {
        let native = match TauriClient::new(window) {
            Ok(client) if client.is_tauri()? => Some(Rc::new(client)),
            Ok(_) | Err(TauriError::BridgeUnavailable) => None,
            Err(error) => return Err(error),
        };
        let runtime = match &native {
            Some(client) => client.host_platform(window)?,
            None => RuntimeKind::Browser,
        };
        if runtime == RuntimeKind::Unknown {
            return Err(TauriError::ApiUnavailable(
                "unsupported native host platform",
            ));
        }
        Ok((runtime, native))
    }

    pub fn detect_runtime(window: &Window) -> Result<RuntimeKind, TauriError> {
        Self::detect(window).map(|(runtime, _)| runtime)
    }

    pub async fn create(window: &Window) -> Result<AppServices, TauriError> {
        let (runtime, native) = Self::detect(window)?;
        if let Some(client) = &native {
            client.load().await?;
        }
        #[cfg(target_arch = "wasm32")]
        let personal_database =
            database::PersonalDatabaseAvailability::new(window, runtime.uses_native_database());
        Ok(AppServices {
            #[cfg(target_arch = "wasm32")]
            personal_database,
            runtime,
            native,
            #[cfg(feature = "image-generation")]
            contextual_image_scope: Default::default(),
            #[cfg(feature = "image-generation")]
            vocabulary_images: Default::default(),
        })
    }
}

impl AppServices {
    pub fn remote_speech(&self) -> remote_speech::RemoteSpeechService {
        remote_speech::RemoteSpeechService(self.clone())
    }
    pub fn maintenance(&self) -> maintenance::MaintenanceService {
        maintenance::MaintenanceService(self.clone())
    }
    pub fn file_export(&self) -> file_export::NativeFileExportService {
        file_export::NativeFileExportService(self.clone())
    }
    pub fn runtime(&self) -> RuntimeKind {
        self.runtime
    }
    fn desktop_native(&self) -> Result<Rc<TauriClient>, TauriError> {
        if self.runtime == RuntimeKind::Browser {
            return Err(TauriError::BridgeUnavailable);
        }
        if !self.runtime.supports_desktop_controls() {
            return Err(TauriError::ApiUnavailable("desktop capability"));
        }
        self.native()
    }
    fn native(&self) -> Result<Rc<TauriClient>, TauriError> {
        self.native.clone().ok_or(TauriError::BridgeUnavailable)
    }
    #[cfg(debug_assertions)]
    pub fn refinement(&self) -> refinement::RefinementService {
        refinement::RefinementService(self.clone())
    }
    pub fn process(&self) -> process::ProcessService {
        process::ProcessService(self.clone())
    }
    pub fn database(&self) -> database::DatabaseService {
        database::DatabaseService(self.clone())
    }
    pub fn ai(&self) -> ai::AiService {
        ai::AiService(self.clone())
    }
    pub fn image(&self) -> image::ImageService {
        image::ImageService(self.clone())
    }
    pub fn multiplayer(&self) -> multiplayer::MultiplayerService {
        multiplayer::MultiplayerService(self.clone())
    }
    pub fn window(&self) -> window::WindowService {
        window::WindowService(self.clone())
    }
    pub fn lifecycle(&self) -> lifecycle::LifecycleService {
        lifecycle::LifecycleService(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runtime_kinds_are_distinct() {
        assert_ne!(RuntimeKind::Browser, RuntimeKind::Desktop);
    }

    #[test]
    fn browser_capabilities_are_unavailable_without_native_bridge() {
        let services = AppServices {
            runtime: RuntimeKind::Browser,
            native: None,
            #[cfg(feature = "image-generation")]
            contextual_image_scope: Default::default(),
            #[cfg(feature = "image-generation")]
            vocabulary_images: Default::default(),
            #[cfg(target_arch = "wasm32")]
            personal_database: database::PersonalDatabaseAvailability::Disabled(
                database::PersonalDatabaseUnavailable::MissingDocument,
            ),
        };
        assert_eq!(services, services.clone());
        assert!(matches!(
            services.native(),
            Err(TauriError::BridgeUnavailable)
        ));
        assert_eq!(services.runtime(), RuntimeKind::Browser);
        assert_eq!(services.database(), services.clone().database());
        assert!(!services.ai().enabled());
        assert!(!services.image().desktop_mode());
    }

    #[test]
    fn android_cannot_use_desktop_adapters() {
        let services = AppServices {
            runtime: RuntimeKind::Android,
            native: None,
            #[cfg(feature = "image-generation")]
            contextual_image_scope: Default::default(),
            #[cfg(feature = "image-generation")]
            vocabulary_images: Default::default(),
            #[cfg(target_arch = "wasm32")]
            personal_database: database::PersonalDatabaseAvailability::Disabled(
                database::PersonalDatabaseUnavailable::NativeManaged,
            ),
        };
        assert!(matches!(
            services.desktop_native(),
            Err(TauriError::ApiUnavailable("desktop capability"))
        ));
        assert!(!services.ai().enabled());
        assert!(!services.image().desktop_mode());
        assert!(services.runtime().uses_native_database());
    }

    #[test]
    fn service_errors_preserve_domain_identity() {
        assert!(matches!(
            ServiceError::InvalidImageId,
            ServiceError::InvalidImageId
        ));
        assert!(
            ServiceError::InvalidResponse("image generation")
                .to_string()
                .contains("image generation")
        );
    }
}
#[cfg(all(feature = "dictionary", target_arch = "wasm32"))]
pub mod dictionary;
#[cfg(feature = "documents")]
pub mod documents;
#[cfg(all(feature = "hanzi", target_arch = "wasm32"))]
pub mod hanzi;
#[cfg(feature = "image-generation")]
pub mod image_generation;
#[cfg(all(feature = "materials", target_arch = "wasm32"))]
pub mod materials;
#[cfg(feature = "monitoring")]
pub mod monitoring;
#[cfg(all(feature = "practice", target_arch = "wasm32"))]
pub mod practice;
#[cfg(feature = "preferences")]
pub mod preferences;
#[cfg(feature = "recorded-audio")]
pub mod recorded_audio;
#[cfg(all(feature = "simulation", target_arch = "wasm32"))]
pub mod simulation;
#[cfg(all(feature = "speech", target_arch = "wasm32"))]
pub mod speech;
#[cfg(all(feature = "word-sets", target_arch = "wasm32"))]
pub mod word_sets;

#[cfg(all(feature = "learning", target_arch = "wasm32"))]
pub mod learning;
