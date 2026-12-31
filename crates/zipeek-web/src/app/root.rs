use super::error_page::ErrorPage;
#[cfg(all(not(debug_assertions), not(feature = "release-e2e")))]
use super::release_deterrent::ReleaseDeterrent;
use super::storage_lifecycle::*;
use crate::documents::DocumentService;
use crate::home::LandingPage;
use crate::platform::ai::AiRuntime;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::hooks::*;
use crate::platform::storage::use_local_storage;
use crate::platform::storage::{
    AppStorageSession, finish_reset_onboarding, personal_data::OpfsStore,
};
use crate::practice::*;
use crate::settings::PreferencesService;
use crate::shared::notifications::NotificationProvider;
use web_sys::{Document, Navigator, Storage, Window};
use yew::prelude::*;
use yew_router::{HashRouter, Switch, prelude::use_route};
use zipeek_application::notifications::AppNotifications;
use zipeek_application::preferences::{KEY as PREFERENCES_KEY, Preferences};
use zipeek_browser::document::BrowserDocument;
use zipeek_browser::static_assets::StaticAssetClient;
use zipeek_browser::storage::StorageGeneration;
use zipeek_browser::time::PerformanceClock;
use zipeek_services::preferences::PreferencesStore;
use zipeek_services::speech::SpeechService;
use zipeek_services::*;

use crate::app::environment::*;
use crate::app::routing::{Route, switch};
use crate::app::shell::app_shell::AppShell;
use crate::appearance::ThemeProvider;
use crate::platform::browser::learning_events::LearningEvents;
use crate::platform::browser::storage_events::BrowserStorageEvents;
use crate::platform::database::boundary::DatabaseBoundary;
use crate::platform::database::provider::DatabaseProvider;
use crate::platform::desktop::lifecycle::DesktopLifecycle;
use crate::platform::desktop::maintenance::MaintenanceProvider;
use crate::platform::desktop::window::WindowChromeProvider;
#[cfg(debug_assertions)]
use crate::platform::diagnostics::RefinementTaskProvider;
use crate::simulator::SimulatorTaskProvider;
use crate::statistics::*;
use zipeek_browser::events::BrowserErrorMonitor;

#[function_component(App)]
pub fn app(props: &AppEnvironment) -> Html {
    let preference_snapshot = use_state_eq(|| props.preferences.read());
    let lifecycle = use_storage_lifecycle(
        props.window.clone(),
        props.document.clone(),
        props.storage_generation.clone(),
    );
    #[cfg(all(not(debug_assertions), not(feature = "release-e2e")))]
    {
        let document = props.document.clone();
        let enabled = lifecycle == StorageLifecycle::Ready
            && props.services.runtime() == RuntimeKind::Browser;
        use_effect_with(enabled, move |enabled| {
            let deterrent = (*enabled).then(|| ReleaseDeterrent::start(document));
            move || drop(deterrent)
        });
    }
    {
        let window = props.window.clone();
        let storage = props.local_storage.clone();
        let notifications = props.notifications.clone();
        let preferences = props.preferences.store().clone();
        let preference_snapshot = preference_snapshot.clone();
        use_effect_with((), move |_| {
            let error_monitor = BrowserErrorMonitor::new(&window);
            let learning_events = LearningEvents::new(&window, notifications.learning.clone());
            let storage_events = BrowserStorageEvents::new(
                &window,
                &storage,
                notifications.clone(),
                preferences.clone(),
            );
            let voice_preferences = preferences.clone();
            let next_snapshot = preference_snapshot.clone();
            let preference_changes = preferences.subscribe(move || {
                let voices = voice_preferences.read();
                next_snapshot.set(voices.clone());
                zipeek_browser::local_speech::configure_voice_preferences(
                    voices.pronunciation_voice,
                    voices.expressive_voice,
                );
                notifications.configuration.publish();
                notifications.navigation.publish();
                notifications.recording.publish();
                notifications.word_sets.publish();
            });
            preference_snapshot.set(preferences.read());
            move || {
                drop((
                    error_monitor,
                    storage_events,
                    learning_events,
                    preference_changes,
                ))
            }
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
            <main
                role="status"
                class="flex min-h-dvh items-center justify-center text-ink"
            >
                {"Returning to onboarding…"}
            </main>
        },
        StorageLifecycle::Unavailable(message) => html! {
            <ErrorPage
                title={Some(AttrValue::from("Browser storage unavailable"))}
                message={Some(AttrValue::from(message))}
            />
        },
    };
    let application = match props.services.runtime() {
        RuntimeKind::Desktop => html! {
            <WindowChromeProvider>
                <crate::platform::desktop::application_windows::ApplicationWindowsProvider>
                    <DesktopLifecycle>{application}</DesktopLifecycle>
                </crate::platform::desktop::application_windows::ApplicationWindowsProvider>
            </WindowChromeProvider>
        },
        RuntimeKind::Browser | RuntimeKind::Android => application,
        RuntimeKind::Unknown => html! {
            <ErrorPage title={Some(AttrValue::from("Unsupported native platform"))} />
        },
    };

    html! {
        <EntryProviders environment={props.clone()}>
            <ContextProvider<Preferences> context={(*preference_snapshot).clone()}>
            <ThemeProvider
                manager={props.theme_manager.clone()}
                appearance_manager={props.appearance_manager.clone()}
            >
                {application}
            </ThemeProvider>
            </ContextProvider<Preferences>>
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
    let database_status = use_database_status();
    let ready = matches!(database_status, DatabaseStatus::Ready(_));
    let dictionary = use_dictionary();
    let route = use_route::<Route>();
    let forced = use_state_eq(|| props.environment.reset_onboarding);
    let entered = use_state_eq(move || {
        if !props.environment.primary_window
            || props.environment.preferences.read().onboarding_complete
        {
            return true;
        }
        [
            PREFERENCES_KEY,
            "zipeek.user_word_sets.v1",
            "zipeek.excluded_words",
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
        let preferences = props.environment.preferences.clone();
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
            let entered = entered.clone();
            let preferences = preferences.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match preferences
                    .update(|preferences| preferences.onboarding_complete = true)
                    .await
                {
                    Ok(()) => entered.set(true),
                    Err(error) => log::error!("Cannot complete onboarding: {error}"),
                }
            });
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
    let workspace = html! {
        <AppShell>
            <Switch<Route> render={switch} />
        </AppShell>
    };
    #[cfg(debug_assertions)]
    let workspace = html! {
        <RefinementTaskProvider>{workspace}</RefinementTaskProvider>
    };

    html! {
        <NotificationProvider>
            <DatabaseBoundary>
                <OperationalProviders environment={props.environment.clone()}>
                            <SimulatorTaskProvider>
                                <PedagogyAnalysisProvider>
                                    <MaintenanceProvider>
                                        <LearningTargetProvider>
                                            <crate::platform::browser::BrowserHistoryRetention />
                                            {workspace}
                                        </LearningTargetProvider>
                                    </MaintenanceProvider>
                                </PedagogyAnalysisProvider>
                            </SimulatorTaskProvider>
                </OperationalProviders>
            </DatabaseBoundary>
        </NotificationProvider>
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
                <ContextProvider<Window> context={environment.window.clone()}>
                    <ContextProvider<Document> context={environment.document.clone()}>
                        <ContextProvider<BrowserDocument> context={environment.browser_document.clone()}>
                            <ContextProvider<StaticAssetClient> context={environment.static_assets.clone()}>
                                <ContextProvider<Navigator> context={environment.navigator.clone()}>
                                    <ContextProvider<Storage> context={environment.local_storage.clone()}>
                                        <ContextProvider<PreferencesService> context={environment.preferences.clone()}>
                                            <ContextProvider<PreferencesStore> context={environment.preferences.store().clone()}>
                                                <ContextProvider<PerformanceClock> context={environment.performance_clock.clone()}>
                                                    <ContextProvider<AppNotifications> context={environment.notifications.clone()}>
                                                        <ContextProvider<AppServices> context={environment.services.clone()}>
                                                            {props.children.clone()}
                                                        </ContextProvider<AppServices>>
                                                    </ContextProvider<AppNotifications>>
                                                </ContextProvider<PerformanceClock>>
                                            </ContextProvider<PreferencesStore>>
                                        </ContextProvider<PreferencesService>>
                                    </ContextProvider<Storage>>
                                </ContextProvider<Navigator>>
                            </ContextProvider<StaticAssetClient>>
                        </ContextProvider<BrowserDocument>>
                    </ContextProvider<Document>>
                </ContextProvider<Window>>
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
