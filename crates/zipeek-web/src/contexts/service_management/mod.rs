use crate::preferences::PreferencesStore;
use crate::services::notifications::Revision;

mod monitor;
mod probe;
mod state;

use crate::{hooks::use_app_environment, services::image_generation};
use monitor::use_service_handle;
pub(crate) use probe::with_timeout;
use yew::prelude::*;
use zipeek_services::process::ServiceStatus;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceAvailability {
    Checking,
    Available,
    Unavailable,
    Failed(String),
}

impl ServiceAvailability {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Checking => "Checking",
            Self::Available => "Available",
            Self::Unavailable => "Unavailable",
            Self::Failed(_) => "Check failed",
        }
    }

    pub fn details(&self) -> Option<&str> {
        match self {
            Self::Failed(message) => Some(message),
            Self::Unavailable => Some("Service not reachable at the configured address"),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceOperation {
    Starting,
    Stopping,
}

#[derive(Clone, PartialEq)]
pub struct ServiceHandle {
    pub name: &'static str,
    pub status: Option<ServiceStatus>,
    pub availability: ServiceAvailability,
    pub busy: bool,
    pub operation: Option<ServiceOperation>,
    pub error: Option<String>,
    pub managed: bool,
    pub start: Callback<()>,
    pub stop: Callback<()>,
    pub refresh: Callback<()>,
}

impl ServiceHandle {
    pub fn supports_start_stop(&self) -> bool {
        self.managed
    }

    pub fn can_start(&self) -> bool {
        self.managed
            && !self.busy
            && self.status.as_ref().is_some_and(|status| {
                matches!(status.phase.as_str(), "stopped" | "failed")
                    && !(status.healthy && !status.owned)
            })
    }

    pub fn can_stop(&self) -> bool {
        self.managed
            && !self.busy
            && self.status.as_ref().is_some_and(|status| {
                status.owned && matches!(status.phase.as_str(), "running" | "reconnected")
            })
    }
}

#[derive(Clone, PartialEq)]
pub struct ServiceContext {
    pub ai: ServiceHandle,
    pub image: ServiceHandle,
    pub speech: ServiceHandle,
}

#[derive(Clone, PartialEq, Properties)]
pub struct ServiceProviderProps {
    pub children: Children,
}

#[function_component(ServiceProvider)]
pub fn service_provider(props: &ServiceProviderProps) -> Html {
    let environment = use_app_environment();
    let config_epoch = use_reducer_eq(Revision::default);
    {
        let config_epoch = config_epoch.clone();
        let notifications = environment.notifications.configuration.clone();
        use_effect_with(notifications, move |notifications| {
            let listener = notifications.subscribe(move || {
                config_epoch.dispatch(());
            });
            move || drop(listener)
        });
    }
    let preferences = PreferencesStore::new(&environment.local_storage).read();
    let process = environment.services.process();
    let ai = use_service_handle(
        "ai",
        environment.is_desktop,
        preferences.ai_url,
        config_epoch.0,
        process.clone(),
    );
    let image = use_service_handle(
        "image",
        environment.is_desktop,
        image_generation::read_api_url(&environment.local_storage),
        config_epoch.0,
        process.clone(),
    );
    let speech = use_service_handle(
        "speech",
        environment.is_desktop,
        "http://127.0.0.1:8799".to_owned(),
        config_epoch.0,
        process,
    );
    let context = ServiceContext { ai, image, speech };

    html! {
        <ContextProvider<ServiceContext> context={context}>
            {props.children.clone()}
        </ContextProvider<ServiceContext>>
    }
}

#[cfg(test)]
mod tests {
    use super::state::{MonitorAction, MonitorState};
    use super::*;
    use std::rc::Rc;
    use zipeek_services::process::ServiceStatus;

    fn handle(managed: bool, running: bool, healthy: bool, owned: bool) -> ServiceHandle {
        ServiceHandle {
            name: "ai",
            status: Some(ServiceStatus {
                service: "ai".to_owned(),
                label: "AI".to_owned(),
                phase: if running { "running" } else { "stopped" }.to_owned(),
                running,
                healthy,
                owned,
                pid: None,
                message: String::new(),
            }),
            availability: if healthy {
                ServiceAvailability::Available
            } else {
                ServiceAvailability::Unavailable
            },
            busy: false,
            operation: None,
            error: None,
            managed,
            start: Callback::from(|()| {}),
            stop: Callback::from(|()| {}),
            refresh: Callback::from(|()| {}),
        }
    }

    #[test]
    fn monitor_state_tracks_refresh_and_management_atomically() {
        let state = Rc::new(MonitorState::default());
        let state = state.reduce(MonitorAction::Refresh);
        assert_eq!(state.refresh_epoch, 1);
        assert_eq!(state.availability, ServiceAvailability::Checking);
        let state = state.reduce(MonitorAction::BeginManagement(ServiceOperation::Starting));
        assert!(state.busy);
        assert_eq!(state.operation, Some(ServiceOperation::Starting));
        let state = state.reduce(MonitorAction::FinishManagement(Err(
            "start failed".to_owned()
        )));
        assert!(!state.busy);
        assert_eq!(state.operation, None);
        assert_eq!(state.refresh_epoch, 2);
        assert_eq!(state.error.as_deref(), Some("start failed"));
        let state = state.reduce(MonitorAction::Checking);
        assert_eq!(state.availability, ServiceAvailability::Checking);
        assert_eq!(state.error, None);
    }

    #[test]
    fn monitor_state_distinguishes_probe_outcomes() {
        let state = Rc::new(MonitorState::default());
        let state = state.reduce(MonitorAction::BrowserStatus(Err(
            probe::ProbeError::Unreachable,
        )));
        assert_eq!(state.availability, ServiceAvailability::Unavailable);
        let state = state.reduce(MonitorAction::BrowserStatus(Err(
            probe::ProbeError::Failed("HTTP 503".to_owned()),
        )));
        assert_eq!(
            state.availability,
            ServiceAvailability::Failed("HTTP 503".to_owned())
        );
        let state = state.reduce(MonitorAction::BrowserStatus(Ok(())));
        assert_eq!(state.availability, ServiceAvailability::Available);
        assert_eq!(state.error, None);
    }

    #[test]
    fn browser_cannot_manage_services() {
        let service = handle(false, false, false, false);
        assert!(!service.supports_start_stop());
        assert!(!service.can_start());
        assert!(!service.can_stop());
    }

    #[test]
    fn externally_owned_service_cannot_be_started_or_stopped() {
        let service = handle(true, false, true, false);
        assert!(service.supports_start_stop());
        assert!(!service.can_start());
        assert!(!service.can_stop());
    }

    #[test]
    fn owned_service_can_be_stopped_and_stopped_service_started() {
        assert!(handle(true, false, false, false).can_start());
        assert!(handle(true, true, true, true).can_stop());
        let mut pending = handle(true, true, true, true);
        pending.busy = true;
        assert!(!pending.can_start());
        assert!(!pending.can_stop());
    }

    #[test]
    fn availability_is_independent_from_process_ownership() {
        let external = handle(true, true, true, false);
        assert_eq!(external.availability, ServiceAvailability::Available);
        assert!(!external.can_stop());
        assert_eq!(ServiceAvailability::Checking.label(), "Checking");
    }
}

#[cfg(test)]
mod retry_tests {
    use super::monitor::next_probe_ticks;

    #[test]
    fn probes_back_off_linearly_and_reset_on_success() {
        assert_eq!(next_probe_ticks(false, 0), (1, 1));
        assert_eq!(next_probe_ticks(false, 1), (2, 2));
        assert_eq!(next_probe_ticks(false, 4), (5, 5));
        assert_eq!(next_probe_ticks(false, 8), (9, 6));
        assert_eq!(next_probe_ticks(true, 8), (0, 6));
        assert_eq!(next_probe_ticks(false, 0), (1, 1));
    }
}
