use std::{cell::RefCell, rc::Rc};
use web_sys::Window;

pub mod ai;
pub mod database;
pub mod image;
pub mod lifecycle;
pub mod process;
mod tauri;

pub use tauri::{TauriError, message};

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("Desktop service capability is unavailable in this runtime")]
    Unavailable,
    #[error("Desktop service operation failed: {0}")]
    Native(#[from] TauriError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeKind {
    Browser,
    Desktop,
}

#[derive(Clone)]
pub struct AppServices {
    runtime: RuntimeKind,
    native: Option<Rc<tauri::TauriClient>>,
}

pub struct ServiceFactory;

thread_local! {
    static SHARED: RefCell<Option<AppServices>> = const { RefCell::new(None) };
}

impl ServiceFactory {
    pub fn create(window: &Window) -> Result<AppServices, TauriError> {
        let native = match tauri::TauriClient::new(window) {
            Ok(client) if client.is_tauri()? => Some(Rc::new(client)),
            Ok(_) | Err(TauriError::BridgeUnavailable | TauriError::ApiUnavailable(_)) => None,
            Err(error) => return Err(error),
        };
        Ok(AppServices {
            runtime: if native.is_some() {
                RuntimeKind::Desktop
            } else {
                RuntimeKind::Browser
            },
            native,
        })
    }

    pub fn initialize(window: &Window) -> Result<AppServices, TauriError> {
        SHARED.with(|slot| {
            if let Some(existing) = slot.borrow().as_ref() {
                return Ok(existing.clone());
            }
            let services = Self::create(window)?;
            *slot.borrow_mut() = Some(services.clone());
            Ok(services)
        })
    }

    pub fn shared() -> Result<AppServices, TauriError> {
        SHARED.with(|slot| {
            if let Some(services) = slot.borrow().as_ref() {
                return Ok(services.clone());
            }
            let window = web_sys::window().ok_or(TauriError::BridgeUnavailable)?;
            Self::initialize(&window)
        })
    }
}

impl AppServices {
    pub fn runtime(&self) -> RuntimeKind {
        self.runtime
    }
    fn native(&self) -> Result<Rc<tauri::TauriClient>, TauriError> {
        self.native.clone().ok_or(TauriError::BridgeUnavailable)
    }
    pub fn process(&self) -> process::ProcessService {
        process::ProcessService(self.clone())
    }
    pub fn database(&self) -> database::DatabaseService {
        database::DatabaseService(self.clone())
    }
    pub fn ai(&self) -> ai::AiService {
        ai::AiService(self.clone())
    }
    pub fn image(&self) -> image::ImageService {
        image::ImageService(self.clone())
    }
    pub fn lifecycle(&self) -> lifecycle::LifecycleService {
        lifecycle::LifecycleService(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runtime_kinds_are_distinct() {
        assert_ne!(RuntimeKind::Browser, RuntimeKind::Desktop);
    }
}
