use crate::appearance::AppearanceManager;
use crate::documents::{DocumentError, DocumentService};
use crate::platform::ai::AiRuntime;
use crate::practice::PracticeProfilesStore;
use crate::practice::PracticeSessionStore;
use crate::settings::PreferencesService;
use crate::settings::PreferencesStore;
use crate::shared::notifications::AppNotifications;
use crate::word_sets::WordSetRepository;
use zipeek_services::AppServices;
use zipeek_services::RuntimeKind;
use zipeek_services::ServiceFactory;

use std::str::FromStr;

use crate::platform::performance_clock::PerformanceClock;
use crate::platform::storage::{AppStorageSession, personal_data::OpfsStore};
use log::Level;
use thiserror::Error;
use wasm_bindgen::JsCast;
use web_sys::{Document, HtmlElement, Navigator, Storage, Window};
use zipeek_browser::document::{BrowserDocument, BrowserDocumentError};
use zipeek_db::wasm::{
    BrowserLockError, BrowserLockService, LockManager, PrivateStorage, PrivateStorageError,
};

use crate::appearance::ThemeManager;
use crate::speech;
use crate::speech::SpeechMode;
use crate::speech::SpeechService;
use yew::prelude::*;

#[derive(Debug, Clone, PartialEq, Properties)]
pub struct AppEnvironment {
    pub root: HtmlElement,
    pub window: Window,
    pub document: Document,
    pub browser_document: BrowserDocument,
    pub document_service: DocumentService,
    pub storage_session: Option<AppStorageSession>,
    pub theme_manager: ThemeManager,
    pub(super) appearance_manager: AppearanceManager,
    pub local_storage: Storage,
    pub(super) preferences: PreferencesService,
    pub(super) word_sets: WordSetRepository,
    pub(super) practice_profiles: PracticeProfilesStore,
    pub navigator: Navigator,
    pub(super) opfs_store: OpfsStore,
    pub(super) performance_clock: PerformanceClock,
    pub(super) speech: SpeechService,
    pub services: AppServices,
    pub(super) ai: AiRuntime,
    pub(super) notifications: AppNotifications,
    pub(super) practice_sessions: PracticeSessionStore,
}

#[derive(Debug, Error)]
pub enum AppEnvironmentError {
    #[error("Database backend setup failed: {0}")]
    DatabaseBackend(String),

    #[error("Window object not found")]
    NoWindow,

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

    #[error("JavaScript inspection failed for {field}: {details}")]
    Inspection {
        field: &'static str,
        details: String,
    },

    #[error("Tauri detection function is missing")]
    MissingCheck,

    #[error("Tauri detection failed: {0}")]
    CheckFailed(String),

    #[error("Tauri detection returned a non-boolean result")]
    InvalidCheckResult,

    #[error("Hostname access failed: {0}")]
    HostnameAccess(String),
}

impl AppEnvironment {
    pub fn new(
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
        let base = document
            .base_uri()
            .map_err(|_| DocumentError::MissingBase)?
            .ok_or(DocumentError::MissingBase)?;
        let document_service = DocumentService::new(&base)?;
        let opfs_store = OpfsStore::new(if window.is_secure_context() {
            PrivateStorage::new(navigator.storage())
        } else {
            Err(PrivateStorageError::Unavailable)
        });

        let local_storage = window
            .local_storage()
            .map_err(|error| AppEnvironmentError::NoStorage(format!("{error:?}")))?
            .ok_or_else(|| {
                AppEnvironmentError::NoStorage("Storage API not available".to_owned())
            })?;

        let preferences = PreferencesService::new(PreferencesStore::new(&local_storage));
        let theme_manager = ThemeManager::new(browser_document.clone(), preferences.clone());
        let appearance_manager = AppearanceManager::new(browser_document.clone());
        let practice_profiles = PracticeProfilesStore::new(local_storage.clone());

        let speech_settings = window
            .session_storage()
            .ok()
            .flatten()
            .and_then(|storage| storage.get_item(speech::E2E_SETTINGS_KEY).ok().flatten());

        let mode = speech::speech_mode(
            speech_settings.as_deref(),
            option_env!("ZIPEEK_E2E_SPEECH") == Some("1"),
        );

        if mode == SpeechMode::Silent {
            let _ = root.set_attribute("data-e2e-speech", "silent");
        }

        let notifications = AppNotifications::default();
        let speech = SpeechService::new(
            window.clone(),
            performance_clock.clone(),
            mode,
            notifications.speech.clone(),
            preferences.clone(),
        );

        let services = ServiceFactory::create(&window)
            .map_err(|error| AppEnvironmentError::CheckFailed(error.to_string()))?;
        let is_desktop = services.runtime() == RuntimeKind::Desktop;
        let desktop_assets = document
            .query_selector("meta[name=zipeek-platform][content=desktop]")
            .ok()
            .flatten()
            .is_some();
        if desktop_assets && !is_desktop {
            return Err(AppEnvironmentError::DatabaseBackend(
                "Desktop assets require native Tauri IPC".into(),
            ));
        }

        let word_set_locks = if window.is_secure_context() {
            LockManager::from_navigator(&navigator).map(BrowserLockService::new)
        } else {
            Err(BrowserLockError::Unavailable)
        };
        let word_sets = WordSetRepository::new(
            local_storage.clone(),
            word_set_locks,
            services.database(),
            preferences.clone(),
            notifications.clone(),
        );

        let ai = AiRuntime::new(
            services.ai(),
            local_storage.clone(),
            window.session_storage().ok().flatten().as_ref(),
        );

        let practice_sessions =
            PracticeSessionStore::new(local_storage.clone(), notifications.sessions.clone());

        Ok(Self {
            root,
            window,
            document,
            browser_document,
            document_service,
            storage_session,
            theme_manager,
            appearance_manager,
            local_storage,
            preferences,
            word_sets,
            practice_profiles,
            navigator,
            opfs_store,
            performance_clock,
            speech,
            services,
            ai,
            notifications,
            practice_sessions,
        })
    }

    pub fn detect_desktop(window: &Window) -> Result<bool, AppEnvironmentError> {
        ServiceFactory::create(window)
            .map(|services| services.runtime() == RuntimeKind::Desktop)
            .map_err(|error| AppEnvironmentError::CheckFailed(error.to_string()))
    }

    pub fn try_get_log_level_from_local_storage(&self, key: &str) -> Option<Level> {
        let value = self.local_storage.get_item(key).ok().flatten()?;

        Level::from_str(&value).ok()
    }
}
