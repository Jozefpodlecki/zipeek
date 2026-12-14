use std::{io::ErrorKind, net::SocketAddr, time::Duration};

use thiserror::Error;
use zipeek_local_tls::service::{
    SERVICE_ACQUIRE_PATH, SERVICE_HEALTH_PATH, SERVICE_SHUTDOWN_PATH, ServiceHealth,
    ServiceHealthStatus, ServiceIdentity, ServiceKind, ServiceLease, ServiceLeaseError,
    ServiceOwnership,
};
#[cfg(test)]
use zipeek_local_tls::ClientTls;

use super::{
    native_http::{HttpError, HttpRequest, Method, Transport, request},
    registry::ServiceKey,
};

pub const HEALTH_TIMEOUT: Duration = Duration::from_millis(500);
const CONTROL_TIMEOUT: Duration = Duration::from_secs(2);
const MAX_HEALTH_BODY: usize = 16 * 1024;

#[derive(Debug, Error)]
pub enum HealthProbeError {
    #[error(transparent)]
    Transport(#[from] HttpError),
    #[error("Health endpoint returned HTTP {0}")]
    HttpStatus(u16),
    #[error("Invalid managed health JSON: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("Incompatible managed identity: expected {expected:?}, received {actual:?}, version {version}, protocol {protocol}")]
    Incompatible {
        expected: ServiceKind,
        actual: ServiceKind,
        version: String,
        protocol: u32,
    },
    #[error("Managed health has invalid backend or ownership metadata")]
    InvalidMetadata,
}

pub fn observe_health(kind: ServiceKey) -> Result<ServiceHealth, HealthProbeError> {
    observe_using(kind, kind.address(), Transport::ManagedTls)
}

#[cfg(test)]
pub fn observe_with_tls(
    kind: ServiceKey,
    address: SocketAddr,
    tls: ClientTls,
) -> Result<ServiceHealth, HealthProbeError> {
    observe_using(kind, address, Transport::ConfiguredTls(tls))
}

#[cfg(test)]
pub fn health_ready_with_tls(kind: ServiceKey, address: SocketAddr, tls: ClientTls) -> bool {
    observe_with_tls(kind, address, tls).is_ok_and(|health| health.is_ready_for(kind.kind()))
}

fn observe_using(
    kind: ServiceKey,
    address: SocketAddr,
    transport: Transport,
) -> Result<ServiceHealth, HealthProbeError> {
    let response = request(
        transport,
        address,
        HttpRequest {
            method: Method::Get,
            path: SERVICE_HEALTH_PATH,
            content_type: "application/json",
            payload: &[],
            extra_headers: &[],
            max_body: MAX_HEALTH_BODY,
            timeout: HEALTH_TIMEOUT,
        },
    )?;
    if response.status != 200 {
        return Err(HealthProbeError::HttpStatus(response.status));
    }
    let health: ServiceHealth = serde_json::from_slice(&response.body)?;
    if !health.identity.is_compatible(kind.kind()) {
        return Err(HealthProbeError::Incompatible {
            expected: kind.kind(),
            actual: health.identity.kind,
            version: health.identity.version,
            protocol: health.identity.protocol_version,
        });
    }
    if !health.is_compatible_for(kind.kind()) {
        return Err(HealthProbeError::InvalidMetadata);
    }
    Ok(health)
}

#[derive(Debug, Error)]
pub enum ServiceControlError {
    #[error(transparent)]
    Health(#[from] HealthProbeError),
    #[error(transparent)]
    Transport(#[from] HttpError),
    #[error(transparent)]
    Lease(#[from] ServiceLeaseError),
    #[error("Service control rejected the request (HTTP {0})")]
    Rejected(u16),
    #[error("Service identity changed during verification")]
    IdentityChanged,
    #[error("Service is no longer ready")]
    NotReady,
    #[error("Service is not owned by this host")]
    OwnershipChanged,
    #[error("Service ownership could not be verified")]
    OwnershipUnavailable,
}

impl ServiceControlError {
    pub fn permits_forced_shutdown(&self) -> bool {
        match self {
            Self::Transport(error) | Self::Health(HealthProbeError::Transport(error)) => {
                unavailable_transport(error)
            }
            _ => false,
        }
    }

    pub fn retryable_claim(&self) -> bool {
        self.permits_forced_shutdown()
            || matches!(self, Self::OwnershipUnavailable | Self::Rejected(503))
    }
}

fn unavailable_transport(error: &HttpError) -> bool {
    match error {
        HttpError::Timeout => true,
        HttpError::Io(error) => matches!(
            error.kind(),
            ErrorKind::TimedOut
                | ErrorKind::WouldBlock
                | ErrorKind::ConnectionRefused
                | ErrorKind::ConnectionReset
                | ErrorKind::ConnectionAborted
                | ErrorKind::BrokenPipe
                | ErrorKind::UnexpectedEof
        ),
        HttpError::Invalid(_) => false,
    }
}

fn matching_health(
    kind: ServiceKey,
    identity: &ServiceIdentity,
) -> Result<ServiceHealth, ServiceControlError> {
    let health = observe_health(kind)?;
    if health.identity != *identity {
        return Err(ServiceControlError::IdentityChanged);
    }
    Ok(health)
}

fn require_owned(
    health: &ServiceHealth,
    lease: &ServiceLease,
) -> Result<(), ServiceControlError> {
    if health.is_owned_by(lease.owner_id()) {
        Ok(())
    } else if health.ownership == ServiceOwnership::Unavailable {
        Err(ServiceControlError::OwnershipUnavailable)
    } else {
        Err(ServiceControlError::OwnershipChanged)
    }
}

pub fn claim(
    kind: ServiceKey,
    identity: &ServiceIdentity,
    lease: &ServiceLease,
) -> Result<ServiceHealth, ServiceControlError> {
    let before = matching_health(kind, identity)?;
    if !before.is_ready_for(kind.kind()) {
        return Err(ServiceControlError::NotReady);
    }
    if before.is_owned_by(lease.owner_id()) {
        return Ok(before);
    }
    match &before.ownership {
        ServiceOwnership::Unmanaged => {},
        ServiceOwnership::Unavailable => return Err(ServiceControlError::OwnershipUnavailable),
        ServiceOwnership::Managed { .. } => return Err(ServiceControlError::OwnershipChanged),
    }
    control(kind, identity, lease, SERVICE_ACQUIRE_PATH)?;
    let after = matching_health(kind, identity)?;
    require_owned(&after, lease)?;
    if !after.is_ready_for(kind.kind()) {
        return Err(ServiceControlError::NotReady);
    }
    Ok(after)
}

pub fn request_shutdown(
    kind: ServiceKey,
    identity: &ServiceIdentity,
    lease: &ServiceLease,
) -> Result<(), ServiceControlError> {
    let current = matching_health(kind, identity)?;
    require_owned(&current, lease)?;
    if current.status == ServiceHealthStatus::Stopping {
        return Ok(());
    }
    control(kind, identity, lease, SERVICE_SHUTDOWN_PATH)
}

fn control(
    kind: ServiceKey,
    identity: &ServiceIdentity,
    lease: &ServiceLease,
    path: &str,
) -> Result<(), ServiceControlError> {
    let payload = lease.control_payload(identity)?;
    let response = request(
        Transport::ManagedTls,
        kind.address(),
        HttpRequest {
            method: Method::Post,
            path,
            content_type: "application/json",
            payload: &payload,
            extra_headers: &[],
            max_body: MAX_HEALTH_BODY,
            timeout: CONTROL_TIMEOUT,
        },
    )?;
    if response.status != 204 {
        return Err(ServiceControlError::Rejected(response.status));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::{Error, ErrorKind};

    use super::{HealthProbeError, HttpError, ServiceControlError};

    #[test]
    fn explicit_identity_and_ownership_failures_never_permit_force() {
        for error in [
            ServiceControlError::IdentityChanged,
            ServiceControlError::OwnershipChanged,
            ServiceControlError::OwnershipUnavailable,
            ServiceControlError::Rejected(403),
            ServiceControlError::Rejected(409),
            ServiceControlError::Health(HealthProbeError::InvalidMetadata),
            ServiceControlError::Transport(HttpError::Io(Error::new(ErrorKind::InvalidData, "invalid TLS"))),
        ] {
            assert!(!error.permits_forced_shutdown());
        }
        assert!(ServiceControlError::Transport(HttpError::Timeout).permits_forced_shutdown());
        assert!(ServiceControlError::Health(HealthProbeError::Transport(HttpError::Io(
            Error::new(ErrorKind::ConnectionRefused, "unreachable"),
        ))).permits_forced_shutdown());
    }
}
