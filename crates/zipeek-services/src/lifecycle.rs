use crate::{
    AppServices, ServiceError, ServiceFactory,
    tauri::{EventSubscription, TauriEvents, commands},
};
use wasm_bindgen::JsValue;

pub use crate::tauri::commands::ShutdownPhase;

#[derive(Clone)]
pub struct LifecycleService(pub(crate) AppServices);

impl LifecycleService {
    pub async fn subscribe<F>(&self, handler: F) -> Result<EventSubscription, ServiceError>
    where
        F: FnMut(JsValue) + 'static,
    {
        let native = self.0.native()?;
        Ok(TauriEvents::new(&native)?
            .listen("zipeek-shutdown", handler)
            .await?)
    }
    pub async fn status(&self) -> Result<ShutdownPhase, ServiceError> {
        Ok(self
            .0
            .native()?
            .execute::<commands::ShutdownStatus>(&())
            .await?)
    }
    pub async fn force_exit(&self) -> Result<(), ServiceError> {
        Ok(self
            .0
            .native()?
            .execute::<commands::ShutdownForceExit>(&())
            .await?)
    }
}

pub fn shared() -> Result<LifecycleService, ServiceError> {
    Ok(ServiceFactory::shared()?.lifecycle())
}
