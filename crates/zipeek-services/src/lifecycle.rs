use crate::{
    AppServices, ServiceError,
    tauri::{EventSubscription, TauriEvents, commands},
};

pub use crate::tauri::commands::ShutdownPhase;

#[derive(Clone)]
pub struct LifecycleService(pub(crate) AppServices);

impl LifecycleService {
    pub async fn subscribe<F>(&self, mut handler: F) -> Result<EventSubscription, ServiceError>
    where
        F: FnMut(Result<ShutdownPhase, ServiceError>) + 'static,
    {
        let native = self.0.desktop_native()?;
        Ok(TauriEvents::new(&native)?
            .listen::<ShutdownPhase, _>("zipeek-shutdown", move |result| {
                handler(result.map_err(ServiceError::from));
            })
            .await?)
    }
    pub async fn status(&self) -> Result<ShutdownPhase, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .execute::<commands::ShutdownStatus>(&())
            .await?)
    }
    pub async fn force_exit(&self) -> Result<(), ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .execute::<commands::ShutdownForceExit>(&())
            .await?)
    }
}
