use crate::documents::DocumentService;
use crate::platform::ai::AiRuntime;
use crate::platform::performance_clock::PerformanceClock;
use crate::platform::storage::{AppStorageSession, personal_data::OpfsStore};
use crate::practice::PracticeProfilesStore;
use crate::practice::PracticeSessionStore;
use crate::settings::PreferencesService;
use crate::shared::notifications::AppNotifications;
use crate::speech::SpeechService;
use yew::*;
use yew_router::{HashRouter, Switch};

use crate::app::environment::AppEnvironment;
use crate::app::routing::{Route, switch};
use crate::app::shell::app_shell::AppShell;
use crate::appearance::ThemeProvider;
use crate::platform::browser::error_monitor::BrowserErrorMonitor;
use crate::platform::browser::storage_events::BrowserStorageEvents;
use crate::platform::browser::learning_events::LearningEvents;
use crate::platform::database::boundary::DatabaseBoundary;
use crate::platform::database::provider::DatabaseProvider;
use crate::platform::desktop::lifecycle::DesktopLifecycle;
use crate::platform::desktop::maintenance::MaintenanceProvider;
use crate::platform::service_management::ServiceProvider;
use crate::practice::PlannedSessionProvider;
use crate::practice::QuizSessionProvider;
use crate::shared::notifications::NotificationProvider;
use crate::simulator::SimulatorTaskProvider;
use crate::statistics::PedagogyAnalysisProvider;
use crate::word_sets::WordSetRepository;

#[function_component(App)]
pub fn app(props: &AppEnvironment) -> Html {
    {
        let window = props.window.clone();
        let storage = props.local_storage.clone();
        let notifications = props.notifications.clone();
        use_effect_with((), move |_| {
            let error_monitor = BrowserErrorMonitor::new(&window);
            let learning_events = LearningEvents::new(&window, notifications.learning.clone());
            let storage_events = BrowserStorageEvents::new(&window, &storage, notifications);
            move || drop((error_monitor, storage_events, learning_events))
        });
    }

    html! {
        <CapabilityProviders environment={props.clone()}>
        <ThemeProvider
            manager={props.theme_manager.clone()}
            appearance_manager={props.appearance_manager.clone()}
        >
            <DesktopLifecycle>
            <NotificationProvider>
            <ServiceProvider>
            <DatabaseProvider>
                <DatabaseBoundary>
                <QuizSessionProvider>
                    <PlannedSessionProvider>
                    <SimulatorTaskProvider>
                    <PedagogyAnalysisProvider>
                    <HashRouter>
                    <MaintenanceProvider>
                    <AppShell>
                        <Switch<Route> render={switch} />
                    </AppShell>
                    </MaintenanceProvider>
                    </HashRouter>
                    </PedagogyAnalysisProvider>
                    </SimulatorTaskProvider>
                    </PlannedSessionProvider>
                    </QuizSessionProvider>
                </DatabaseBoundary>
            </DatabaseProvider>
            </ServiceProvider>
            </NotificationProvider>
            </DesktopLifecycle>
        </ThemeProvider>
        </CapabilityProviders>
    }
}

#[derive(Properties, PartialEq)]
struct CapabilityProvidersProps {
    environment: AppEnvironment,
    children: Children,
}

#[function_component(CapabilityProviders)]
fn capability_providers(props: &CapabilityProvidersProps) -> Html {
    let environment = &props.environment;
    html! {
        <ContextProvider<Option<AppStorageSession>> context={environment.storage_session.clone()}>
        <ContextProvider<DocumentService> context={environment.document_service.clone()}>
        <ContextProvider<web_sys::Window> context={environment.window.clone()}>
            <ContextProvider<web_sys::Document> context={environment.document.clone()}>
                <ContextProvider<zipeek_browser::document::BrowserDocument> context={environment.browser_document.clone()}>
                    <ContextProvider<web_sys::Navigator> context={environment.navigator.clone()}>
                        <ContextProvider<web_sys::Storage> context={environment.local_storage.clone()}>
                            <ContextProvider<PreferencesService> context={environment.preferences.clone()}>
                                <ContextProvider<WordSetRepository> context={environment.word_sets.clone()}>
                                    <ContextProvider<PracticeProfilesStore> context={environment.practice_profiles.clone()}>
                                        <ContextProvider<PracticeSessionStore> context={environment.practice_sessions.clone()}>
                                            <ContextProvider<OpfsStore> context={environment.opfs_store.clone()}>
                                                <ContextProvider<PerformanceClock> context={environment.performance_clock.clone()}>
                                                    <ContextProvider<SpeechService> context={environment.speech.clone()}>
                                                        <ContextProvider<AiRuntime> context={environment.ai.clone()}>
                                                            <ContextProvider<AppNotifications> context={environment.notifications.clone()}>
                                                                <ContextProvider<zipeek_services::AppServices> context={environment.services.clone()}>
                                                                    {props.children.clone()}
                                                                </ContextProvider<zipeek_services::AppServices>>
                                                            </ContextProvider<AppNotifications>>
                                                        </ContextProvider<AiRuntime>>
                                                    </ContextProvider<SpeechService>>
                                                </ContextProvider<PerformanceClock>>
                                            </ContextProvider<OpfsStore>>
                                        </ContextProvider<PracticeSessionStore>>
                                    </ContextProvider<PracticeProfilesStore>>
                                </ContextProvider<WordSetRepository>>
                            </ContextProvider<PreferencesService>>
                        </ContextProvider<web_sys::Storage>>
                    </ContextProvider<web_sys::Navigator>>
                </ContextProvider<zipeek_browser::document::BrowserDocument>>
            </ContextProvider<web_sys::Document>>
        </ContextProvider<web_sys::Window>>
        </ContextProvider<DocumentService>>
        </ContextProvider<Option<AppStorageSession>>>
    }
}
