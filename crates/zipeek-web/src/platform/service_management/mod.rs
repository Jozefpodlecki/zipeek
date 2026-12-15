use crate::platform::service_hooks::{use_is_desktop, use_native_process};
use crate::shared::notifications::Revision;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use yew::prelude::*;
use zipeek_local_tls::{SPEECH_URL, service::ServiceKind};
use zipeek_services::{
    monitoring as probe,
    process::{ProcessService, ServiceFailure, ServicePhase, ServiceStatus},
};

mod monitor;
mod state;

use monitor::use_service_handle;
pub use zipeek_services::monitoring::with_timeout;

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
    pub kind: ServiceKind,
    pub status: Option<ServiceStatus>,
    pub availability: ServiceAvailability,
    pub busy: bool,
    pub operation: Option<ServiceOperation>,
    pub error: Option<ServiceFailure>,
    access: ServiceAccess,
    pub start: Callback<()>,
    pub stop: Callback<()>,
    pub refresh: Callback<()>,
}

impl ServiceHandle {
    pub const fn name(&self) -> &'static str {
        self.kind.name()
    }

    pub const fn label(&self) -> &'static str {
        service_label(self.kind)
    }

    pub fn is_running(&self) -> bool {
        self.access != ServiceAccess::Unavailable
            && self.operation.is_none()
            && !matches!(&self.availability, ServiceAvailability::Failed(_))
            && self.status.as_ref().is_some_and(|status| {
                status.owned
                    && status.healthy
                    && matches!(status.phase, ServicePhase::Running | ServicePhase::Reconnected)
            })
    }

    pub fn can_refresh(&self) -> bool {
        self.access != ServiceAccess::Unavailable
            && !self.busy
            && !matches!(self.availability, ServiceAvailability::Checking)
    }

    pub fn supports_start_stop(&self) -> bool {
        self.access == ServiceAccess::Managed
    }

    pub fn can_start(&self) -> bool {
        self.supports_start_stop()
            && !self.busy
            && self.status.as_ref().is_some_and(ServiceStatus::can_start)
    }

    pub fn can_stop(&self) -> bool {
        self.supports_start_stop()
            && !self.busy
            && self.status.as_ref().is_some_and(ServiceStatus::can_stop)
    }
}

const fn service_label(kind: ServiceKind) -> &'static str {
    match kind {
        ServiceKind::Ai => "Language AI",
        ServiceKind::Image => "Image generation",
        ServiceKind::Speech => "Speech",
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ServiceAccess {
    Managed,
    External,
    Unavailable,
}

#[derive(Clone, PartialEq)]
enum ServiceConnection {
    Managed(ProcessService),
    External(String),
    Unavailable,
}

#[derive(Clone, PartialEq)]
struct ServiceTarget {
    kind: ServiceKind,
    connection: ServiceConnection,
}

impl ServiceTarget {
    fn access(&self) -> ServiceAccess {
        match &self.connection {
            ServiceConnection::Managed(_) => ServiceAccess::Managed,
            ServiceConnection::External(_) => ServiceAccess::External,
            ServiceConnection::Unavailable => ServiceAccess::Unavailable,
        }
    }

    fn available(&self) -> bool {
        self.access() != ServiceAccess::Unavailable
    }

    fn managed_process(&self) -> Option<&ProcessService> {
        match &self.connection {
            ServiceConnection::Managed(process) => Some(process),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MonitorScope {
    Desktop,
    TrustedSpeech,
    Dormant,
}

impl MonitorScope {
    fn resolve(self, kind: ServiceKind, desktop: bool, process: ProcessService) -> ServiceTarget {
        let connection = match self {
            Self::Desktop if desktop => ServiceConnection::Managed(process),
            Self::TrustedSpeech if zipeek_browser::local_speech::allowed() => {
                if desktop {
                    ServiceConnection::Managed(process)
                } else {
                    ServiceConnection::External(SPEECH_URL.to_owned())
                }
            }
            _ => ServiceConnection::Unavailable,
        };
        ServiceTarget { kind, connection }
    }
}

#[hook]
fn use_scoped_service(kind: ServiceKind, scope: MonitorScope) -> ServiceHandle {
    let desktop = use_is_desktop();
    let process = use_native_process();
    let notifications = use_notification_bus();
    let config_epoch = use_reducer_eq(Revision::default);
    {
        let config_epoch = config_epoch.clone();
        use_effect_with(notifications.configuration.clone(), move |notification| {
            let listener = notification.subscribe(move || config_epoch.dispatch(()));
            move || drop(listener)
        });
    }
    let target = scope.resolve(kind, desktop, process);
    use_service_handle(target, config_epoch.0)
}

#[hook]
pub fn use_monitored_service(kind: ServiceKind) -> ServiceHandle {
    use_scoped_service(kind, MonitorScope::Desktop)
}

#[hook]
pub fn use_required_service(kind: ServiceKind, required: bool) -> ServiceHandle {
    let scope = if required {
        MonitorScope::Desktop
    } else {
        MonitorScope::Dormant
    };
    use_scoped_service(kind, scope)
}

#[hook]
pub fn use_speech_cache_status() -> ServiceHandle {
    use_scoped_service(ServiceKind::Speech, MonitorScope::TrustedSpeech)
}
