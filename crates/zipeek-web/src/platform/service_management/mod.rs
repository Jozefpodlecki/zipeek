use crate::platform::service_hooks::{use_is_desktop, use_native_process};
use crate::shared::notifications::use_notification_bus;
use crate::settings::use_preferences_service;
use crate::shared::notifications::Revision;

mod monitor;
mod probe;
mod state;

use crate::platform::image_generation;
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
    let cap_is_desktop = use_is_desktop();
    let cap_native_process = use_native_process();
    let cap_notifications = use_notification_bus();
    let cap_preferences = use_preferences_service();
    let config_epoch = use_reducer_eq(Revision::default);
    {
        let config_epoch = config_epoch.clone();
        let notifications = cap_notifications.configuration.clone();
        use_effect_with(notifications, move |notifications| {
            let listener = notifications.subscribe(move || {
                config_epoch.dispatch(());
            });
            move || drop(listener)
        });
    }
    let preferences = cap_preferences.read();
    let process = cap_native_process.clone();
    let ai = use_service_handle(
        "ai",
        cap_is_desktop,
        preferences.ai_url,
        config_epoch.0,
        process.clone(),
    );
    let image = use_service_handle(
        "image",
        cap_is_desktop,
        cap_preferences.image_server_url(),
        config_epoch.0,
        process.clone(),
    );
    let speech = use_service_handle(
        "speech",
        cap_is_desktop,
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


