use std::{
    io,
    path::PathBuf,
    process,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode, header, uri::Authority},
    response::IntoResponse,
    routing::{get, post},
};
use tokio::sync::watch;
use uuid::Uuid;

use super::{
    SERVICE_ACQUIRE_PATH, SERVICE_HEALTH_PATH, SERVICE_PROTOCOL_VERSION,
    SERVICE_RELEASE_PATH, SERVICE_SHUTDOWN_PATH, ServiceApplication, ServiceHealth,
    ServiceHealthStatus, ServiceIdentity, ServiceInstanceId, ServiceKind, ServiceOwnerId,
    ServiceLeaseError, ServiceOwnership,
    lease::{ControlRequest, LeaseTransaction, ownership_directory},
};

struct ControlState {
    identity: ServiceIdentity,
    backend: String,
    directory: PathBuf,
    lifecycle: watch::Sender<ControlLifecycle>,
}

#[derive(Clone)]
enum ControlLifecycle {
    Ready(Option<ServiceOwnerId>),
    Stopping(ServiceOwnerId),
}

impl ControlLifecycle {
    fn owner(&self) -> Option<&ServiceOwnerId> {
        match self {
            Self::Ready(owner) => owner.as_ref(),
            Self::Stopping(owner) => Some(owner),
        }
    }

    fn status(&self) -> ServiceHealthStatus {
        match self {
            Self::Ready(_) => ServiceHealthStatus::Ready,
            Self::Stopping(_) => ServiceHealthStatus::Stopping,
        }
    }

    fn transition(
        self,
        action: ControlAction,
        owner_id: ServiceOwnerId,
    ) -> Result<Self, StatusCode> {
        match (self, action) {
            (Self::Ready(_), ControlAction::Acquire) => Ok(Self::Ready(Some(owner_id))),
            (Self::Ready(Some(current)), ControlAction::Release) if current == owner_id => {
                Ok(Self::Ready(None))
            }
            (Self::Ready(Some(current)), ControlAction::Shutdown) if current == owner_id => {
                Ok(Self::Stopping(owner_id))
            }
            (Self::Stopping(current), ControlAction::Shutdown) if current == owner_id => {
                Ok(Self::Stopping(current))
            }
            _ => Err(StatusCode::CONFLICT),
        }
    }
}

#[derive(Clone)]
pub struct ServiceControl(Arc<ControlState>);

impl ServiceControl {
    pub fn new(kind: ServiceKind, backend: impl Into<String>) -> io::Result<Self> {
        Self::new_in(kind, backend.into(), ownership_directory()?)
    }

    fn new_in(kind: ServiceKind, backend: String, directory: PathBuf) -> io::Result<Self> {
        let started_at_unix_ms = u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?.as_millis()).map_err(io::Error::other)?;
        if backend.trim().is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Missing service backend"));
        }
        let (lifecycle, _) = watch::channel(ControlLifecycle::Ready(None));
        Ok(Self(Arc::new(ControlState {
            identity: ServiceIdentity {
                application: ServiceApplication::Zipeek,
                kind,
                version: env!("CARGO_PKG_VERSION").to_owned(),
                protocol_version: SERVICE_PROTOCOL_VERSION,
                instance_id: ServiceInstanceId(Uuid::new_v4().to_string()),
                process_id: process::id(),
                started_at_unix_ms,
            },
            backend,
            directory,
            lifecycle,
        })))
    }

    pub fn health(&self) -> ServiceHealth {
        let snapshot = self.0.lifecycle.borrow().clone();
        let (snapshot, ownership) = if snapshot.owner().is_none() {
            (snapshot, ServiceOwnership::Unmanaged)
        } else {
            match self.ownership_transaction() {
                Ok(transaction) => {
                    let snapshot = self.0.lifecycle.borrow().clone();
                    let ownership = match snapshot.owner() {
                        Some(owner_id) => match transaction.active_credential() {
                            Ok(Some(credential)) if credential.owner_id == *owner_id => {
                                ServiceOwnership::Managed { owner_id: owner_id.clone() }
                            }
                            Ok(_) => ServiceOwnership::Unmanaged,
                            Err(_) => ServiceOwnership::Unavailable,
                        },
                        None => ServiceOwnership::Unmanaged,
                    };
                    (snapshot, ownership)
                }
                Err(_) => (snapshot, ServiceOwnership::Unavailable),
            }
        };
        ServiceHealth {
            identity: self.0.identity.clone(),
            status: snapshot.status(),
            backend: self.0.backend.clone(),
            ownership,
        }
    }

    fn ownership_transaction(&self) -> Result<LeaseTransaction, ServiceLeaseError> {
        LeaseTransaction::begin(&self.0.directory, self.0.identity.kind)
    }

    pub async fn wait_for_shutdown(&self) {
        let mut receiver = self.0.lifecycle.subscribe();
        loop {
            let stopping = matches!(&*receiver.borrow_and_update(), ControlLifecycle::Stopping(_));
            if stopping || receiver.changed().await.is_err() {
                return;
            }
        }
    }

    pub fn router(&self, allow_control: bool) -> Router {
        let router = Router::new().route(SERVICE_HEALTH_PATH, get(health));
        let router = if allow_control {
            router
                .route(SERVICE_ACQUIRE_PATH, post(acquire))
                .route(SERVICE_RELEASE_PATH, post(release))
                .route(SERVICE_SHUTDOWN_PATH, post(shutdown))
        } else {
            router
        };
        router.layer(DefaultBodyLimit::max(2048)).with_state(self.clone())
    }

    fn apply(&self, headers: &HeaderMap, request: ControlRequest, action: ControlAction) -> Result<(), StatusCode> {
        if !valid_control_headers(headers, self.0.identity.kind) || request.instance_id != self.0.identity.instance_id {
            return Err(StatusCode::FORBIDDEN);
        }
        let transaction = self.ownership_transaction().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        let active = transaction.active_credential().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        if !active.is_some_and(|credential| credential.matches(&request.credential)) {
            return Err(StatusCode::FORBIDDEN);
        }
        let current = self.0.lifecycle.borrow().clone();
        let next = current.transition(action, request.credential.owner_id)?;
        self.0.lifecycle.send_replace(next);
        drop(transaction);
        Ok(())
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum ControlAction {
    Acquire,
    Release,
    Shutdown,
}

fn valid_control_headers(headers: &HeaderMap, kind: ServiceKind) -> bool {
    if headers.contains_key(header::ORIGIN) {
        return false;
    }
    let mut hosts = headers.get_all(header::HOST).iter();
    let Some(host) = hosts.next() else { return false; };
    hosts.next().is_none() && host.to_str().ok()
        .and_then(|host| host.parse::<Authority>().ok())
        .is_some_and(|authority| {
            matches!(authority.host(), "localhost" | "127.0.0.1")
                && authority.port_u16() == Some(kind.port())
        })
}

async fn health(State(control): State<ServiceControl>) -> Result<impl IntoResponse, StatusCode> {
    let health = tokio::task::spawn_blocking(move || control.health())
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(health)))
}

async fn apply_control(
    control: ServiceControl,
    headers: HeaderMap,
    request: ControlRequest,
    action: ControlAction,
) -> Result<StatusCode, StatusCode> {
    tokio::task::spawn_blocking(move || control.apply(&headers, request, action))
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)??;
    Ok(StatusCode::NO_CONTENT)
}

async fn acquire(
    State(control): State<ServiceControl>,
    headers: HeaderMap,
    Json(request): Json<ControlRequest>,
) -> Result<StatusCode, StatusCode> {
    apply_control(control, headers, request, ControlAction::Acquire).await
}

async fn release(
    State(control): State<ServiceControl>,
    headers: HeaderMap,
    Json(request): Json<ControlRequest>,
) -> Result<StatusCode, StatusCode> {
    apply_control(control, headers, request, ControlAction::Release).await
}

async fn shutdown(
    State(control): State<ServiceControl>,
    headers: HeaderMap,
    Json(request): Json<ControlRequest>,
) -> Result<StatusCode, StatusCode> {
    apply_control(control, headers, request, ControlAction::Shutdown).await
}

#[cfg(test)]
mod tests {
    use super::{ControlAction, ControlRequest, ServiceControl, ServiceHealthStatus, ServiceKind, ServiceOwnership};
    use crate::service::{ServiceLease, ServiceLeaseError};
    use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
    use std::{env, fs, path::PathBuf};
    use uuid::Uuid;

    struct TestRoot(PathBuf);

    impl Drop for TestRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn ownership_is_exclusive_and_recoverable() {
        let root = TestRoot(env::temp_dir().join(format!("zipeek-ownership-{}", Uuid::new_v4())));
        let control = ServiceControl::new_in(ServiceKind::Ai, "fixture".into(), root.0.clone()).unwrap();
        let identity = control.health().identity;
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("localhost:1430"));
        let lease = ServiceLease::acquire_in(&root.0, ServiceKind::Ai).unwrap();
        assert!(matches!(ServiceLease::acquire_in(&root.0, ServiceKind::Ai), Err(ServiceLeaseError::Busy)));
        let payload = lease.control_payload(&identity).unwrap();
        let request = || serde_json::from_slice::<ControlRequest>(&payload).unwrap();
        assert_eq!(control.apply(&headers, request(), ControlAction::Acquire), Ok(()));
        assert!(matches!(control.health().ownership, ServiceOwnership::Managed { .. }));
        headers.insert(header::ORIGIN, HeaderValue::from_static("https://example.com"));
        assert_eq!(control.apply(&headers, request(), ControlAction::Shutdown), Err(StatusCode::FORBIDDEN));
        headers.remove(header::ORIGIN);
        headers.insert(header::HOST, HeaderValue::from_static("localhost:1431"));
        assert_eq!(control.apply(&headers, request(), ControlAction::Shutdown), Err(StatusCode::FORBIDDEN));
        headers.insert(header::HOST, HeaderValue::from_static("localhost:1430"));
        assert_eq!(control.apply(&headers, request(), ControlAction::Release), Ok(()));
        assert_eq!(control.apply(&headers, request(), ControlAction::Shutdown), Err(StatusCode::CONFLICT));
        assert_eq!(control.apply(&headers, request(), ControlAction::Acquire), Ok(()));
        drop(lease);
        assert_eq!(control.health().ownership, ServiceOwnership::Unmanaged);
        let next = ServiceLease::acquire_in(&root.0, ServiceKind::Ai).unwrap();
        assert_eq!(control.apply(&headers, request(), ControlAction::Acquire), Err(StatusCode::FORBIDDEN));
        let payload = next.control_payload(&identity).unwrap();
        let request = || serde_json::from_slice::<ControlRequest>(&payload).unwrap();
        assert_eq!(control.apply(&headers, request(), ControlAction::Acquire), Ok(()));
        assert_eq!(control.apply(&headers, request(), ControlAction::Shutdown), Ok(()));
        assert_eq!(control.health().status, ServiceHealthStatus::Stopping);
        assert_eq!(control.apply(&headers, request(), ControlAction::Shutdown), Ok(()));
        assert_eq!(control.apply(&headers, request(), ControlAction::Acquire), Err(StatusCode::CONFLICT));
        assert_eq!(control.apply(&headers, request(), ControlAction::Release), Err(StatusCode::CONFLICT));
    }

    #[test]
    fn lease_cannot_authorize_another_kind_or_instance() {
        let root = TestRoot(env::temp_dir().join(format!("zipeek-instance-{}", Uuid::new_v4())));
        let first = ServiceControl::new_in(ServiceKind::Ai, "fixture".into(), root.0.clone()).unwrap();
        let second = ServiceControl::new_in(ServiceKind::Ai, "fixture".into(), root.0.clone()).unwrap();
        let speech = ServiceControl::new_in(ServiceKind::Speech, "fixture".into(), root.0.clone()).unwrap();
        let lease = ServiceLease::acquire_in(&root.0, ServiceKind::Ai).unwrap();
        assert!(matches!(lease.control_payload(&speech.health().identity), Err(ServiceLeaseError::IdentityMismatch)));
        let payload = lease.control_payload(&second.health().identity).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("localhost:1430"));
        assert!(first.apply(&headers, serde_json::from_slice(&payload).unwrap(), ControlAction::Acquire).is_err());
        assert_eq!(first.health().ownership, ServiceOwnership::Unmanaged);
    }

    #[test]
    fn identity_requires_matching_kind_and_protocol() {
        let root = TestRoot(env::temp_dir().join(format!("zipeek-identity-{}", Uuid::new_v4())));
        let control = ServiceControl::new_in(ServiceKind::Ai, "fixture".into(), root.0.clone()).unwrap();
        let mut health = control.health();
        assert!(health.is_ready_for(ServiceKind::Ai));
        assert!(!health.is_ready_for(ServiceKind::Speech));
        health.identity.protocol_version += 1;
        assert!(!health.is_ready_for(ServiceKind::Ai));
    }
}
