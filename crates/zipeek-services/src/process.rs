use crate::{
    AppServices, ServiceFactory,
    tauri::{Command, commands},
};

pub use crate::tauri::commands::ServiceStatus;

#[derive(Clone)]
pub struct ProcessService(pub(crate) AppServices);

impl ProcessService {
    async fn run<C>(&self, name: &str) -> Result<ServiceStatus, String>
    where
        C: Command<Args = commands::Service, Output = ServiceStatus>,
    {
        self.0
            .native()
            .map_err(|e| e.to_string())?
            .execute::<C>(&commands::Service {
                service: name.to_owned(),
            })
            .await
            .map_err(|e| e.to_string())
    }
    pub async fn start(&self, name: &str) -> Result<ServiceStatus, String> {
        self.run::<commands::StartService>(name).await
    }
    pub async fn stop(&self, name: &str) -> Result<ServiceStatus, String> {
        self.run::<commands::StopService>(name).await
    }
    pub async fn status(&self, name: &str) -> Result<ServiceStatus, String> {
        self.run::<commands::ServiceStatusCommand>(name).await
    }
}

pub async fn start(name: &str) -> Result<ServiceStatus, String> {
    ServiceFactory::shared()
        .map_err(|e| e.to_string())?
        .process()
        .start(name)
        .await
}
pub async fn stop(name: &str) -> Result<ServiceStatus, String> {
    ServiceFactory::shared()
        .map_err(|e| e.to_string())?
        .process()
        .stop(name)
        .await
}
pub async fn status(name: &str) -> Result<ServiceStatus, String> {
    ServiceFactory::shared()
        .map_err(|e| e.to_string())?
        .process()
        .status(name)
        .await
}
