use crate::{
    AppServices, ServiceError,
    tauri::{Command, commands},
};

pub use zipeek_local_tls::service::{
    ServiceFailure, ServiceFailureKind, ServicePhase, ServiceStatus,
};

#[derive(Clone, PartialEq)]
pub struct ProcessService(pub(crate) AppServices);

impl ProcessService {
    pub async fn startup_enabled(&self) -> Result<bool, ServiceError> {
        self.0
            .desktop_native()?
            .execute::<commands::ServiceStartupEnabled>(&())
            .await
            .map_err(ServiceError::from)
    }

    pub async fn save_startup(&self, enabled: bool) -> Result<bool, ServiceError> {
        self.0
            .desktop_native()?
            .execute::<commands::SaveServiceStartup>(&commands::SaveServiceStartupArguments {
                enabled,
            })
            .await
            .map_err(ServiceError::from)
    }

    async fn run<C>(&self, name: &str) -> Result<ServiceStatus, ServiceError>
    where
        C: Command<Args = commands::Service, Output = ServiceStatus>,
    {
        self.0
            .desktop_native()?
            .execute::<C>(&commands::Service {
                service: name.to_owned(),
            })
            .await
            .map_err(ServiceError::from)
    }
    pub async fn start(&self, name: &str) -> Result<ServiceStatus, ServiceError> {
        self.run::<commands::StartService>(name).await
    }
    pub async fn stop(&self, name: &str) -> Result<ServiceStatus, ServiceError> {
        self.run::<commands::StopService>(name).await
    }
    pub async fn status(&self, name: &str) -> Result<ServiceStatus, ServiceError> {
        self.run::<commands::ServiceStatusCommand>(name).await
    }
}
