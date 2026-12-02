mod character_study_review;
pub(crate) mod learning_simulator_task;
pub(crate) use character_study_review::CharacterReview;
mod palette_preview;
pub(crate) use palette_preview::PalettePreview;
mod hsk_preferences_selector;
pub(crate) use hsk_preferences_selector::HskPreferencesSelector;
pub(crate) mod audio;
pub(crate) mod browse;
pub(crate) mod courses;
pub(crate) mod events;
pub(crate) mod games;
pub(crate) mod home;
pub(crate) mod input;
pub(crate) mod practice;
pub(crate) mod providers;
pub(crate) mod shell;
pub(crate) mod translation;

mod activity_picker;
mod ai_stream_progress;
pub(crate) mod desktop_lifecycle;
pub(crate) mod desktop_maintenance;
pub(crate) mod hanzi_stroke_reference;
mod hsk_picker;
mod loader;
mod route_placeholder;
mod settings;
mod setup_choice;
pub(crate) mod stage_transition;
pub(crate) use stage_transition::{AppStageTransition, StageEntrance};

pub(crate) use audio::listen_button::ListenButton;
pub(crate) use audio::speaking_recorder::SpeakingRecorder;

pub use home::daily_word_card::DailyWordCard;
pub(crate) use home::landing::LandingPage;
pub use home::word_spotlight::WordSpotlight;

pub(crate) use practice::session::planned_session_provider::{
    PlannedSessionContext, PlannedSessionProvider,
};
pub(crate) use practice::session::quiz_session_provider::{
    QuizSessionContext, QuizSessionProvider,
};
pub(crate) use practice::setup::exercises_panel::PracticeExercisesPanel;
pub(crate) use practice::setup::flow_navigation::PracticeFlowNavigation;
pub(crate) use practice::setup::panels::PracticeVocabularyPanel;
pub(crate) use practice::setup::path_selector::PracticePathSelector;
pub(crate) use practice::setup::summary::PracticeSetupSummary;

pub(crate) use providers::browse_provider::BrowseProvider;
pub use providers::database_boundary::DatabaseBoundary;
pub use providers::database_provider::DatabaseProvider;
pub use providers::theme_provider::ThemeProvider;
pub(crate) use providers::notification_provider::{ExportOperation, Notification, NotificationKind, NotificationService, NotificationProvider};
pub(crate) use providers::word_sets_provider::{WordSetsCommand, WordSetsProvider};

pub use shell::app_shell::AppShell;
pub use shell::background::Background;
pub use shell::layout::{Layout, SearchBar};
pub use shell::navigation::Navigation;
pub use shell::navigation_tile::NavigationTile;
pub use shell::theme_toggle::ThemeToggle;
pub(crate) use shell::themed_background::ThemedBackground;

pub(crate) use translation::sentence_word_bank::SentenceWordBank;
pub(crate) use translation::translation_feedback::TranslationFeedback;

pub use loader::Loader;
pub use route_placeholder::RoutePlaceholder;
pub use settings::SettingsWidget;
pub(crate) use setup_choice::SetupChoice;

pub(crate) use ai_stream_progress::AiStreamProgress;
pub(crate) mod course_learning_progress;

pub(crate) mod confirmation_dialog;
