use js_sys::{Function, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::tauri::{EventSubscription, TauriEvents};
use crate::{AppServices, ServiceError, TauriError, message};
use serde::{Serialize, de::DeserializeOwned};
pub use zipeek_application::runtime::{
    ApplicationWindowStatus, MaintenancePhase, SessionAdmission,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowAction {
    Minimize,
    ToggleMaximize,
    Close,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WindowService(pub(crate) AppServices);

impl WindowService {
    pub fn supports_additional_windows(&self) -> bool {
        self.0.runtime().supports_desktop_controls()
    }

    pub async fn status(&self) -> Result<ApplicationWindowStatus, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("application_window_status", &())
            .await?)
    }

    pub async fn open_application_window(&self) -> Result<(), ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("application_window_open", &())
            .await?)
    }

    pub async fn acquire_practice(&self, id: &str) -> Result<SessionAdmission, ServiceError> {
        #[derive(Serialize)]
        struct Acquire<'a> {
            id: &'a str,
        }
        Ok(self
            .0
            .desktop_native()?
            .invoke("practice_acquire", &Acquire { id })
            .await?)
    }

    pub async fn can_mutate_practice(
        &self,
        id: &str,
        token: Option<u64>,
    ) -> Result<bool, ServiceError> {
        #[derive(Serialize)]
        struct Access<'a> {
            id: &'a str,
            token: Option<u64>,
        }
        Ok(self
            .0
            .desktop_native()?
            .invoke("practice_can_mutate", &Access { id, token })
            .await?)
    }

    pub async fn release_practice(&self, token: u64) -> Result<(), ServiceError> {
        #[derive(Serialize)]
        struct Release {
            token: u64,
        }
        Ok(self
            .0
            .desktop_native()?
            .invoke("practice_release", &Release { token })
            .await?)
    }

    pub async fn focus_practice(&self) -> Result<(), ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("practice_focus", &())
            .await?)
    }

    pub async fn confirm_application_close(&self) -> Result<(), ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("application_close_confirmed", &())
            .await?)
    }

    pub async fn cancel_close(&self) -> Result<(), ServiceError> {
        if !self.supports_additional_windows() {
            return Ok(());
        }
        Ok(self
            .0
            .desktop_native()?
            .invoke("application_close_cancel", &())
            .await?)
    }

    pub async fn recover_resources(&self) -> Result<(), ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("application_recover_resources", &())
            .await?)
    }

    pub async fn subscribe<T, F>(
        &self,
        name: &str,
        mut handler: F,
    ) -> Result<EventSubscription, ServiceError>
    where
        T: DeserializeOwned + 'static,
        F: FnMut(Result<T, ServiceError>) + 'static,
    {
        let native = self.0.desktop_native()?;
        Ok(TauriEvents::new(&native)?
            .listen(name, move |result| {
                handler(result.map_err(ServiceError::from))
            })
            .await?)
    }
    fn function(object: &JsValue, name: &'static str) -> Result<Function, TauriError> {
        Reflect::get(object, &JsValue::from_str(name))
            .map_err(|error| TauriError::JavaScript(message(error)))?
            .dyn_into::<Function>()
            .map_err(|_| TauriError::ApiUnavailable(name))
    }

    async fn call(
        &self,
        name: &'static str,
        argument: Option<JsValue>,
    ) -> Result<JsValue, ServiceError> {
        let native = self.0.desktop_native()?;
        let module = Reflect::get(native.runtime(), &JsValue::from_str("window"))
            .map_err(|error| TauriError::JavaScript(message(error)))?;
        let window = Self::function(&module, "getCurrentWindow")?
            .call0(&module)
            .map_err(|error| TauriError::JavaScript(message(error)))?;
        let method = Self::function(&window, name)?;
        let result = match argument {
            Some(value) => method.call1(&window, &value),
            None => method.call0(&window),
        };
        let promise = result
            .map_err(|error| TauriError::Invocation {
                command: name,
                details: message(error),
            })?
            .dyn_into::<Promise>()
            .map_err(|_| TauriError::InvalidResponse(name))?;
        Ok(JsFuture::from(promise)
            .await
            .map_err(|error| TauriError::Invocation {
                command: name,
                details: message(error),
            })?)
    }

    pub async fn is_decorated(&self) -> Result<bool, ServiceError> {
        self.call("isDecorated", None)
            .await?
            .as_bool()
            .ok_or(ServiceError::InvalidResponse("window decorations"))
    }

    pub async fn is_maximized(&self) -> Result<bool, ServiceError> {
        self.call("isMaximized", None)
            .await?
            .as_bool()
            .ok_or(ServiceError::InvalidResponse("window maximization"))
    }

    pub async fn set_decorations(&self, decorated: bool) -> Result<(), ServiceError> {
        self.call("setDecorations", Some(JsValue::from_bool(decorated)))
            .await?;
        Ok(())
    }

    pub async fn perform(&self, action: WindowAction) -> Result<(), ServiceError> {
        let method = match action {
            WindowAction::Minimize => "minimize",
            WindowAction::ToggleMaximize => "toggleMaximize",
            WindowAction::Close => "close",
        };
        self.call(method, None).await?;
        Ok(())
    }
}
