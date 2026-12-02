use yew::*;
use yew_router::{HashRouter, Switch};

use crate::components::desktop_lifecycle::DesktopLifecycle;
use crate::components::desktop_maintenance::MaintenanceProvider;
use crate::components::learning_simulator_task::SimulatorTaskProvider;
use crate::services::{
    browser_error_monitor::BrowserErrorMonitor, browser_storage_events::BrowserStorageEvents,
};
use crate::{
    AppEnvironment,
    components::{
        AppShell, DatabaseBoundary, DatabaseProvider, PlannedSessionProvider, QuizSessionProvider,
        ThemeProvider, NotificationProvider,
    },
    contexts::service_management::ServiceProvider,
    route::*,
};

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
