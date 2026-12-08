use super::error_page::ErrorPage;
use super::storage_lifecycle::{StorageLifecycle, use_storage_lifecycle};
use crate::documents::DocumentService;
use crate::home::LandingPage;
use crate::platform::ai::AiRuntime;
use crate::platform::performance_clock::PerformanceClock;
use crate::platform::storage::use_local_storage;
use crate::platform::storage::{
    AppStorageSession, StorageGeneration, finish_reset_onboarding, personal_data::OpfsStore,
};
use crate::practice::PracticeProfilesStore;
use crate::practice::PracticeSessionStore;
use crate::settings::PREFERENCES_KEY;
use crate::settings::PreferencesService;
use crate::shared::notifications::AppNotifications;
use crate::speech::SpeechService;
use yew::*;
use yew_router::{HashRouter, Switch, prelude::use_route};

use crate::app::environment::{AppEnvironment, OperationalCapabilities};
use crate::app::routing::{Route, switch};
use crate::app::shell::app_shell::AppShell;
use crate::appearance::ThemeProvider;
use crate::platform::browser::error_monitor::BrowserErrorMonitor;
use crate::platform::browser::learning_events::LearningEvents;
use crate::platform::browser::storage_events::BrowserStorageEvents;
use crate::platform::database::boundary::DatabaseBoundary;
use crate::platform::database::provider::DatabaseProvider;
use crate::platform::desktop::lifecycle::DesktopLifecycle;
use crate::platform::desktop::maintenance::MaintenanceProvider;
use crate::platform::desktop::window::WindowChromeProvider;
use crate::practice::PlannedSessionProvider;
use crate::practice::QuizSessionProvider;
use crate::shared::notifications::NotificationProvider;
use crate::simulator::SimulatorTaskProvider;
use crate::statistics::{LearningTargetProvider, PedagogyAnalysisProvider};
use crate::word_sets::WordSetRepository;

#[function_component(App)]
pub fn app(props: &AppEnvironment) -> Html {
    let lifecycle = use_storage_lifecycle(
        props.window.clone(),
        props.document.clone(),
        props.storage_generation.clone(),
    );
    #[cfg(all(not(debug_assertions), not(feature = "release-e2e")))]
    {
        let document = props.document.clone();
        let enabled = lifecycle == StorageLifecycle::Ready
            && props.services.runtime() == zipeek_services::RuntimeKind::Browser;
        use_effect_with(enabled, move |enabled| {
            let deterrent =
                (*enabled).then(|| super::release_deterrent::ReleaseDeterrent::start(document));
            move || drop(deterrent)
        });
    }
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

    let application = html! {
        <HashRouter>
            <DatabaseProvider>
                <EntryBoundary environment={props.clone()} />
            </DatabaseProvider>
        </HashRouter>
    };
    let application = match lifecycle {
        StorageLifecycle::Ready => application,
        StorageLifecycle::Reloading => html! {
            <main role="status" class="flex min-h-dvh items-center justify-center text-ink">
                {"Returning to onboarding…"}
            </main>
        },
        StorageLifecycle::Unavailable(message) => html! {
            <ErrorPage title={Some(AttrValue::from("Browser storage unavailable"))} message={Some(AttrValue::from(message))} />
        },
    };
    let application = match props.services.runtime() {
        zipeek_services::RuntimeKind::Desktop => html! {
            <WindowChromeProvider>
                <DesktopLifecycle>{application}</DesktopLifecycle>
            </WindowChromeProvider>
        },
        zipeek_services::RuntimeKind::Browser => application,
    };

    html! {
        <EntryProviders environment={props.clone()}>
            <ThemeProvider
                manager={props.theme_manager.clone()}
                appearance_manager={props.appearance_manager.clone()}
            >
                {application}
            </ThemeProvider>
        </EntryProviders>
    }
}

#[derive(Properties, PartialEq)]
struct EntryProps {
    environment: AppEnvironment,
}

#[function_component(EntryBoundary)]
fn entry_boundary(props: &EntryProps) -> Html {
    let storage = use_local_storage();
    let database_status = crate::platform::database::hooks::use_database_status();
    let ready = matches!(
        database_status,
        crate::platform::database::context::DatabaseStatus::Ready(_)
    );
    let dictionary = crate::platform::database::hooks::use_dictionary();
    let route = use_route::<Route>();
    let forced = use_state_eq(|| props.environment.reset_onboarding);
    let entered = use_state_eq(move || {
        [
            PREFERENCES_KEY,
            "zipeek.user_word_sets.v1",
            "zipeek.excluded_words",
            "zipeek.courses.progress.v1",
        ]
        .iter()
        .any(|key| storage.get_item(key).ok().flatten().is_some())
    });
    let home = matches!(route, Some(Route::Home));
    {
        let entered = entered.clone();
        use_effect_with((home, *forced), move |(home, forced)| {
            if !home && !forced {
                entered.set(true);
            }
        });
    }
    let on_enter = {
        let entered = entered.clone();
        let forced = forced.clone();
        let window = props.environment.window.clone();
        Callback::from(move |_: MouseEvent| {
            if !ready || dictionary.database().is_err() {
                return;
            }
            if *forced {
                if let Err(error) = finish_reset_onboarding(&window) {
                    log::error!("Could not complete reset onboarding: {error}");
                    return;
                }
                forced.set(false);
            }
            entered.set(true);
        })
    };
    if *forced || (home && !*entered) {
        html! { <LandingPage {on_enter} start_configuring={*forced} /> }
    } else {
        html! { <OperationalApplication environment={props.environment.clone()} /> }
    }
}

#[function_component(OperationalApplication)]
fn operational_application(props: &EntryProps) -> Html {
    html! {
        <DatabaseBoundary>
            <OperationalProviders environment={props.environment.clone()}>
                <NotificationProvider>
                    <QuizSessionProvider>
                        <PlannedSessionProvider>
                            <SimulatorTaskProvider>
                                <PedagogyAnalysisProvider>
                                    <MaintenanceProvider>
                                        <LearningTargetProvider>
                                        <AppShell>
                                            <Switch<Route> render={switch} />
                                        </AppShell>
                                        </LearningTargetProvider>
                                    </MaintenanceProvider>
                                </PedagogyAnalysisProvider>
                            </SimulatorTaskProvider>
                        </PlannedSessionProvider>
                    </QuizSessionProvider>
                </NotificationProvider>
            </OperationalProviders>
        </DatabaseBoundary>
    }
}

#[derive(Properties, PartialEq)]
struct CapabilityProvidersProps {
    environment: AppEnvironment,
    children: Children,
}

#[function_component(EntryProviders)]
fn entry_providers(props: &CapabilityProvidersProps) -> Html {
    let environment = &props.environment;
    html! {
        <ContextProvider<Option<AppStorageSession>> context={environment.storage_session.clone()}>
            <ContextProvider<Option<StorageGeneration>> context={environment.storage_generation.clone()}>
                <ContextProvider<web_sys::Window> context={environment.window.clone()}>
                    <ContextProvider<web_sys::Document> context={environment.document.clone()}>
                        <ContextProvider<zipeek_browser::document::BrowserDocument> context={environment.browser_document.clone()}>
                            <ContextProvider<web_sys::Navigator> context={environment.navigator.clone()}>
                                <ContextProvider<web_sys::Storage> context={environment.local_storage.clone()}>
                                    <ContextProvider<PreferencesService> context={environment.preferences.clone()}>
                                        <ContextProvider<WordSetRepository> context={environment.word_sets.clone()}>
                                            <ContextProvider<PerformanceClock> context={environment.performance_clock.clone()}>
                                                <ContextProvider<AppNotifications> context={environment.notifications.clone()}>
                                                    <ContextProvider<zipeek_services::AppServices> context={environment.services.clone()}>
                                                        {props.children.clone()}
                                                    </ContextProvider<zipeek_services::AppServices>>
                                                </ContextProvider<AppNotifications>>
                                            </ContextProvider<PerformanceClock>>
                                        </ContextProvider<WordSetRepository>>
                                    </ContextProvider<PreferencesService>>
                                </ContextProvider<web_sys::Storage>>
                            </ContextProvider<web_sys::Navigator>>
                        </ContextProvider<zipeek_browser::document::BrowserDocument>>
                    </ContextProvider<web_sys::Document>>
                </ContextProvider<web_sys::Window>>
            </ContextProvider<Option<StorageGeneration>>>
        </ContextProvider<Option<AppStorageSession>>>
    }
}

#[function_component(OperationalProviders)]
fn operational_providers(props: &CapabilityProvidersProps) -> Html {
    let environment = &props.environment;
    let capabilities = use_memo(props.environment.clone(), OperationalCapabilities::new);
    html! {
        <ContextProvider<DocumentService> context={environment.document_service.clone()}>
            <ContextProvider<OpfsStore> context={capabilities.opfs_store.clone()}>
                <ContextProvider<PracticeProfilesStore> context={capabilities.practice_profiles.clone()}>
                    <ContextProvider<PracticeSessionStore> context={capabilities.practice_sessions.clone()}>
                        <ContextProvider<SpeechService> context={capabilities.speech.clone()}>
                            <ContextProvider<AiRuntime> context={capabilities.ai.clone()}>
                                {props.children.clone()}
                            </ContextProvider<AiRuntime>>
                        </ContextProvider<SpeechService>>
                    </ContextProvider<PracticeSessionStore>>
                </ContextProvider<PracticeProfilesStore>>
            </ContextProvider<OpfsStore>>
        </ContextProvider<DocumentService>>
    }
}
