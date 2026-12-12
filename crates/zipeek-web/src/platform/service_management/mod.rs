use crate::platform::service_hooks::{use_is_desktop, use_native_process};
use crate::settings::use_preferences_service;
use crate::shared::notifications::Revision;
use crate::shared::notifications::use_notification_bus;

mod monitor;
use zipeek_services::monitoring as probe;
use zipeek_local_tls::{AI_URL, SPEECH_URL, is_previous_managed_ai_url};
mod state;

use monitor::use_service_handle;
use yew::prelude::*;
pub use zipeek_services::monitoring::with_timeout;
use zipeek_services::process::{ServiceFailure, ServiceStatus};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServiceAvailability {
    NotChecked,
    Checking,
    Available,
    Unavailable,
    Failed(String),
}

impl ServiceAvailability {
    pub fn label(&self) -> &'static str {
        match self {
            Self::NotChecked => "Not checked",
            Self::Checking => "Checking",
            Self::Available => "Available",
            Self::Unavailable => "Unavailable",
            Self::Failed(_) => "Check failed",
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
    pub error: Option<ServiceFailure>,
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
                    && !status.owned
                    && !status.healthy
            })
    }

    pub fn can_stop(&self) -> bool {
        self.managed
            && !self.busy
            && self.status.as_ref().is_some_and(|status| {
                status.owned
                    && matches!(
                        status.phase.as_str(),
                        "running" | "reconnected" | "unreachable"
                    )
            })
    }
}

#[hook]
pub fn use_monitored_service(name: &'static str, active: bool) -> ServiceHandle {
    let managed = use_is_desktop();
    let process = use_native_process();
    let notifications = use_notification_bus();
    let preferences = use_preferences_service();
    let config_epoch = use_reducer_eq(Revision::default);
    {
        let config_epoch = config_epoch.clone();
        use_effect_with(notifications.configuration.clone(), move |notification| {
            let listener = notification.subscribe(move || config_epoch.dispatch(()));
            move || drop(listener)
        });
    }
    let endpoint = match name {
        "ai" => {
            let url = preferences.read().ai_url;
            if is_previous_managed_ai_url(&url) { AI_URL.to_owned() } else { url }
        },
        "image" => preferences.image_server_url(),
        "speech" => SPEECH_URL.to_owned(),
        _ => String::new(),
    };
    use_service_handle(name, active, managed, endpoint, config_epoch.0, process)
}
