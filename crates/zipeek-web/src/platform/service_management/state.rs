use super::{ServiceAvailability, ServiceOperation, probe};
use std::rc::Rc;
use yew::prelude::*;
use zipeek_services::process::ServiceStatus;

#[derive(Clone)]
pub struct MonitorState {
    pub status: Option<ServiceStatus>,
    pub availability: ServiceAvailability,
    pub error: Option<String>,
    pub busy: bool,
    pub operation: Option<ServiceOperation>,
    pub refresh_epoch: u64,
}

impl Default for MonitorState {
    fn default() -> Self {
        Self {
            status: None,
            availability: ServiceAvailability::NotChecked,
            error: None,
            busy: false,
            operation: None,
            refresh_epoch: 0,
        }
    }
}

pub enum MonitorAction {
    Deactivate,
    Refresh,
    Checking,
    NativeStatus(Result<ServiceStatus, String>),
    BrowserStatus(Result<(), probe::ProbeError>),
    BeginManagement(ServiceOperation),
    FinishManagement(Result<ServiceStatus, String>),
}

impl Reducible for MonitorState {
    type Action = MonitorAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            MonitorAction::Deactivate => {
                next = Self::default();
                next.refresh_epoch = self.refresh_epoch;
            }
            MonitorAction::Refresh => {
                next.availability = ServiceAvailability::Checking;
                next.error = None;
                next.refresh_epoch = next.refresh_epoch.wrapping_add(1);
            }
            MonitorAction::Checking => {
                next.availability = ServiceAvailability::Checking;
                next.error = None;
            }
            MonitorAction::NativeStatus(result) => match result {
                Ok(status) => {
                    next.availability = if status.healthy {
                        ServiceAvailability::Available
                    } else {
                        ServiceAvailability::Unavailable
                    };
                    next.status = Some(status);
                    next.error = None;
                }
                Err(message) => {
                    next.availability = ServiceAvailability::Failed(message.clone());
                    next.error = Some(message);
                }
            },
            MonitorAction::BrowserStatus(result) => {
                next.status = None;
                next.error = None;
                next.availability = match result {
                    Ok(()) => ServiceAvailability::Available,
                    Err(probe::ProbeError::Unreachable) => ServiceAvailability::Unavailable,
                    Err(probe::ProbeError::Failed(message)) => ServiceAvailability::Failed(message),
                };
            }
            MonitorAction::BeginManagement(operation) => {
                next.busy = true;
                next.operation = Some(operation);
                next.error = None;
            }
            MonitorAction::FinishManagement(result) => {
                next.busy = false;
                next.operation = None;
                match result {
                    Ok(status) => {
                        next.status = Some(status);
                        next.error = None;
                    }
                    Err(message) => next.error = Some(message),
                }
                next.refresh_epoch = next.refresh_epoch.wrapping_add(1);
            }
        }
        Rc::new(next)
    }
}
