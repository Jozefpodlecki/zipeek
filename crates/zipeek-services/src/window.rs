use js_sys::{Function, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::{AppServices, ServiceError, TauriError, message};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowAction {
    Minimize,
    ToggleMaximize,
    Close,
}

#[derive(Clone)]
pub struct WindowService(pub(crate) AppServices);

impl WindowService {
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
