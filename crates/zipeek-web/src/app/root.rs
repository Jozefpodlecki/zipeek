use yew::*;
use yew_router::{HashRouter, Switch};

use crate::platform::desktop::lifecycle::DesktopLifecycle;
use crate::platform::desktop::maintenance::MaintenanceProvider;
use crate::simulator::task::SimulatorTaskProvider;
use crate::platform::browser::error_monitor::BrowserErrorMonitor;
use crate::platform::browser::storage_events::BrowserStorageEvents;
use crate::app::environment::AppEnvironment;
use crate::app::shell::app_shell::AppShell;
use crate::platform::database::boundary::DatabaseBoundary;
use crate::platform::database::provider::DatabaseProvider;
use crate::practice::components::session::planned_session_provider::PlannedSessionProvider;
use crate::practice::components::session::quiz_session_provider::QuizSessionProvider;
use crate::appearance::provider::ThemeProvider;
use crate::shared::notifications::provider::NotificationProvider;
use crate::platform::service_management::ServiceProvider;
use crate::app::routing::{Route, switch};

#[function_component(App)]
pub fn app(props: &AppEnvironment) -> Html {
    {
        let window = props.window.clone();
        let storage = props.local_storage.clone();
        let notifications = props.notifications.clone();
        use_effect_with((), move |_| {
            let error_monitor = BrowserErrorMonitor::new(&window);
            let storage_events = BrowserStorageEvents::new(&window, &storage, notifications);
            move || drop((error_monitor, storage_events))
        });
    }

    html! {
        <ContextProvider<AppEnvironment> context={props.clone()}>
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
                    <HashRouter>
                    <MaintenanceProvider>
                    <AppShell>
                        <Switch<Route> render={switch} />
                    </AppShell>
                    </MaintenanceProvider>
                    </HashRouter>
                    </SimulatorTaskProvider>
                    </PlannedSessionProvider>
                    </QuizSessionProvider>
                </DatabaseBoundary>
            </DatabaseProvider>
            </ServiceProvider>
            </NotificationProvider>
            </DesktopLifecycle>
        </ThemeProvider>
        </ContextProvider<AppEnvironment>>
    }
}
