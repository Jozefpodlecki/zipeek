use super::{ServiceAvailability, ServiceOperation, probe};
use std::rc::Rc;
use yew::prelude::*;
use zipeek_services::process::{ServiceFailure, ServiceFailureKind, ServiceStatus};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ManagementOperation {
    pub id: u64,
    pub kind: ServiceOperation,
}

#[derive(Clone)]
pub struct MonitorState {
    pub status: Option<ServiceStatus>,
    pub availability: ServiceAvailability,
    pub error: Option<ServiceFailure>,
    pub operation: Option<ManagementOperation>,
    pub refresh_epoch: u64,
}

impl Default for MonitorState {
    fn default() -> Self {
        Self {
            status: None,
            availability: ServiceAvailability::NotChecked,
            error: None,
            operation: None,
            refresh_epoch: 0,
        }
    }
}

pub enum MonitorAction {
    Deactivate,
    Refresh,
    Checking,
    NativeStatus(u64, Result<ServiceStatus, String>),
    BrowserStatus(u64, Result<(), probe::ProbeError>),
    BeginManagement(ManagementOperation),
    FinishManagement(u64, Result<ServiceStatus, String>),
}

impl Reducible for MonitorState {
    type Action = MonitorAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            MonitorAction::Deactivate => {
                next = Self::default();
                next.refresh_epoch = self.refresh_epoch.wrapping_add(1);
            }
            MonitorAction::Refresh => {
                next.availability = ServiceAvailability::Checking;
                next.refresh_epoch = next.refresh_epoch.wrapping_add(1);
            }
            MonitorAction::Checking => {
                next.availability = ServiceAvailability::Checking;
            }
            MonitorAction::NativeStatus(epoch, _)
                if next.operation.is_some() || epoch != next.refresh_epoch => {}
            MonitorAction::NativeStatus(_, result) => match result {
                Ok(status) => {
                    next.availability = if status.healthy {
                        ServiceAvailability::Available
                    } else {
                        ServiceAvailability::Unavailable
                    };
                    if status.failure.is_some() {
                        next.error = None;
                    }
                    next.status = Some(status);
                }
                Err(message) => {
                    next.availability = ServiceAvailability::Failed(message);
                }
            },
            MonitorAction::BrowserStatus(epoch, _)
                if epoch != next.refresh_epoch || next.operation.is_some() => {}
            MonitorAction::BrowserStatus(_, result) => {
                next.status = None;
                next.error = None;
                next.availability = match result {
                    Ok(()) => ServiceAvailability::Available,
                    Err(probe::ProbeError::Unreachable) => ServiceAvailability::Unavailable,
                    Err(probe::ProbeError::Failed(message)) => ServiceAvailability::Failed(message),
                };
            }
            MonitorAction::BeginManagement(operation) => {
                if next.operation.is_some() {
                    return self;
                }
                next.operation = Some(operation);
                next.error = None;
                next.refresh_epoch = next.refresh_epoch.wrapping_add(1);
            }
            MonitorAction::FinishManagement(id, result) => {
                if next.operation.is_none_or(|operation| operation.id != id) {
                    return self;
                }
                let operation = next.operation.take().map(|operation| operation.kind);
                match result {
                    Ok(status) => {
                        next.availability = if status.healthy {
                            ServiceAvailability::Available
                        } else {
                            ServiceAvailability::Unavailable
                        };
                        next.status = Some(status);
                        next.error = None;
                    }
                    Err(details) => {
                        next.error = Some(ServiceFailure {
                            kind: if operation == Some(ServiceOperation::Stopping) {
                                ServiceFailureKind::Stop
                            } else {
                                ServiceFailureKind::Start
                            },
                            details,
                        });
                    }
                }
                next.refresh_epoch = next.refresh_epoch.wrapping_add(1);
            }
        }
        Rc::new(next)
    }
}
