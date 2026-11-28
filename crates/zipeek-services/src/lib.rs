use std::{cell::RefCell, fmt, rc::Rc};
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
    #[error("Desktop service returned an invalid {0} response")]
    InvalidResponse(&'static str),
    #[error("Image server returned an invalid persistent identifier")]
    InvalidImageId,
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

impl PartialEq for AppServices {
    fn eq(&self, other: &Self) -> bool {
        self.runtime == other.runtime
            && match (&self.native, &other.native) {
                (Some(left), Some(right)) => Rc::ptr_eq(left, right),
                (None, None) => true,
                _ => false,
            }
    }
}

impl fmt::Debug for AppServices {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AppServices")
            .field("runtime", &self.runtime)
            .finish_non_exhaustive()
    }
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

    #[test]
    fn browser_capabilities_are_unavailable_without_native_bridge() {
        let services = AppServices {
            runtime: RuntimeKind::Browser,
            native: None,
        };
        assert_eq!(services, services.clone());
        assert!(matches!(
            services.native(),
            Err(TauriError::BridgeUnavailable)
        ));
        assert_eq!(services.runtime(), RuntimeKind::Browser);
        assert_eq!(services.database(), services.clone().database());
        assert!(!services.ai().enabled());
        assert!(!services.image().desktop_mode());
    }

    #[test]
    fn service_errors_preserve_domain_identity() {
        assert!(matches!(
            ServiceError::InvalidImageId,
            ServiceError::InvalidImageId
        ));
        assert!(
            ServiceError::InvalidResponse("image generation")
                .to_string()
                .contains("image generation")
        );
    }
}
