use crate::appearance::*;
use crate::documents::*;
use crate::platform::ai::AiRuntime;
use crate::practice::*;
use crate::settings::PreferencesService;
use zipeek_application::notifications::AppNotifications;
use zipeek_browser::local_speech::configure_origin;
use zipeek_services::preferences::PreferencesStore;
use zipeek_services::*;

use std::str::FromStr;

use crate::platform::storage::{
    AppStorageSession, personal_data::OpfsStore, reset_onboarding_pending,
};
use log::Level;
use thiserror::Error;
use wasm_bindgen::JsCast;
use web_sys::{Document, HtmlElement, Navigator, Storage, Window};
use zipeek_browser::document::*;
use zipeek_browser::http::BrowserHttpClient;
use zipeek_browser::static_assets::StaticAssetClient;
use zipeek_browser::storage::*;
use zipeek_browser::time::PerformanceClock;

use yew::prelude::*;
use zipeek_services::speech::*;

#[derive(Debug, Clone, PartialEq, Properties)]
pub struct AppEnvironment {
    pub primary_window: bool,
    pub root: HtmlElement,
    pub window: Window,
    pub document: Document,
    pub browser_document: BrowserDocument,
    pub static_assets: StaticAssetClient,
    pub document_service: DocumentService,
    pub storage_session: Option<AppStorageSession>,
    pub storage_generation: Option<StorageGeneration>,
    pub reset_onboarding: bool,
    pub theme_manager: ThemeManager,
    pub(super) appearance_manager: AppearanceManager,
    pub local_storage: Storage,
    pub(super) preferences: PreferencesService,
    pub navigator: Navigator,
    pub(super) performance_clock: PerformanceClock,
    pub services: AppServices,
    pub(super) notifications: AppNotifications,
}

#[derive(Debug, Error)]
pub enum AppEnvironmentError {
    #[error(transparent)]
    StorageGeneration(#[from] StorageGenerationError),

    #[error(transparent)]
    NativeHost(#[from] TauriError),

    #[error("Database backend setup failed: {0}")]
    DatabaseBackend(String),

    #[error("Performance API is unavailable")]
    NoPerformance,

    #[error("Document object not found")]
    NoDocument,

    #[error(transparent)]
    Documents(#[from] DocumentError),

    #[error("Application root element not found")]
    NoRoot,

    #[error("Document root element unavailable: {0}")]
    NoDocumentRoot(#[from] BrowserDocumentError),

    #[error("Browser localStorage is unavailable: {0}")]
    NoStorage(String),
}

impl AppEnvironment {
    pub async fn new(
        window: Window,
        storage_session: Option<AppStorageSession>,
    ) -> Result<Self, AppEnvironmentError> {
        let document = window.document().ok_or(AppEnvironmentError::NoDocument)?;

        let root = document
            .get_element_by_id("root")
            .ok_or(AppEnvironmentError::NoRoot)?
            .unchecked_into::<HtmlElement>();

        let navigator = window.navigator();
        let performance_clock = PerformanceClock::new(
            window
                .performance()
                .ok_or(AppEnvironmentError::NoPerformance)?,
        );

        let browser_document = BrowserDocument::new(document.clone())?;
        let static_assets = StaticAssetClient::new(
            BrowserHttpClient::new(window.clone()),
            browser_document.clone(),
        );
        let document_service = DocumentService::new(static_assets.clone())?;
        let local_storage = window
            .local_storage()
            .map_err(|error| AppEnvironmentError::NoStorage(format!("{error:?}")))?
            .ok_or_else(|| {
                AppEnvironmentError::NoStorage("Storage API not available".to_owned())
            })?;

        let notifications = AppNotifications::default();
        let services = ServiceFactory::create(&window).await?;
        let primary_window = if services.window().supports_additional_windows() {
            services
                .window()
                .status()
                .await
                .map_err(|error| AppEnvironmentError::DatabaseBackend(error.to_string()))?
                .primary
        } else {
            true
        };
        services
            .connect_audio_ownership()
            .await
            .map_err(|error| AppEnvironmentError::DatabaseBackend(error.to_string()))?;
        let native_storage = services.runtime().uses_native_database();
        let desktop_assets = document
            .query_selector("meta[name=zipeek-platform][content=desktop]")
            .ok()
            .flatten()
            .is_some();
        if desktop_assets && !native_storage {
            return Err(AppEnvironmentError::DatabaseBackend(
                "Native assets require native Tauri IPC".into(),
            ));
        }

        let storage_generation = if native_storage {
            None
        } else {
            Some(StorageGeneration::initialize(
                &local_storage,
                "zipeek.installation.v1",
            )?)
        };
        let reset_onboarding = !native_storage && reset_onboarding_pending(&window)?;
        let preferences = PreferencesService::new(
            PreferencesStore::connect(&local_storage, storage_generation.clone(), &services)
                .await
                .map_err(|error| AppEnvironmentError::NoStorage(error.to_string()))?,
        );
        let theme_manager = ThemeManager::new(browser_document.clone(), preferences.clone());
        let appearance_manager = AppearanceManager::new(browser_document.clone());

        Ok(Self {
            primary_window,
            root,
            window,
            document,
            browser_document,
            static_assets,
            document_service,
            storage_session,
            storage_generation,
            reset_onboarding,
            theme_manager,
            appearance_manager,
            local_storage,
            preferences,
            navigator,
            performance_clock,
            services,
            notifications,
        })
    }

    pub fn detect_native_storage(window: &Window) -> Result<bool, AppEnvironmentError> {
        Ok(ServiceFactory::detect_runtime(window)?.uses_native_database())
    }

    pub fn try_get_log_level_from_local_storage(&self, key: &str) -> Option<Level> {
        let value = self.local_storage.get_item(key).ok().flatten()?;

        Level::from_str(&value).ok()
    }
}

#[derive(Clone, PartialEq)]
pub struct OperationalCapabilities {
    pub opfs_store: OpfsStore,
    pub practice_profiles: PracticeProfilesStore,
    pub practice_sessions: PracticeSessionStore,
    pub speech: SpeechService,
    pub ai: AiRuntime,
}

impl OperationalCapabilities {
    pub fn new(environment: &AppEnvironment) -> Self {
        let window = &environment.window;
        let local_storage = &environment.local_storage;
        let notifications = &environment.notifications;
        let practice_profiles = PracticeProfilesStore::new(environment.preferences.store().clone());
        let opfs_store = OpfsStore::new(if window.is_secure_context() {
            PrivateStorage::new(environment.navigator.storage())
        } else {
            Err(PrivateStorageError::Unavailable)
        });

        match window.location().origin() {
            Ok(origin) => configure_origin(window, &origin),
            Err(error) => {
                log::warn!("Could not determine local speech origin: {error:?}");
                configure_origin(window, "");
            }
        }
        let speech_settings = window
            .session_storage()
            .ok()
            .flatten()
            .and_then(|storage| storage.get_item(E2E_SETTINGS_KEY).ok().flatten());

        let mode = SpeechMode::from_settings(
            speech_settings.as_deref(),
            option_env!("ZIPEEK_E2E_SPEECH") == Some("1"),
        );

        if mode == SpeechMode::Silent {
            let _ = environment.root.set_attribute("data-e2e-speech", "silent");
        }

        let voice_preferences = environment.preferences.read();
        zipeek_browser::local_speech::configure_voice_preferences(
            voice_preferences.pronunciation_voice,
            voice_preferences.expressive_voice,
        );
        let speech = SpeechService::new(
            window.clone(),
            environment.performance_clock.clone(),
            mode,
            notifications.speech.clone(),
            environment.preferences.store().clone(),
        );

        let ai = AiRuntime::new(
            environment.services.ai(),
            environment.preferences.store().clone(),
            window.session_storage().ok().flatten().as_ref(),
        );

        let practice_sessions = PracticeSessionStore::new(
            local_storage.clone(),
            environment.preferences.store().clone(),
            environment.services.window(),
            notifications.sessions.clone(),
            environment.storage_generation.clone(),
            LockManager::from_navigator(&window.navigator()).map(BrowserLockService::new),
        );

        Self {
            opfs_store,
            practice_profiles,
            practice_sessions,
            speech,
            ai,
        }
    }
}
