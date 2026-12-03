use web_sys::console::error_1;
use web_sys::console::error_2;
use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{ErrorEvent, PromiseRejectionEvent, Window};

pub(crate) struct BrowserErrorMonitor {
    _error: EventListener,
    _rejection: EventListener,
}

impl BrowserErrorMonitor {
    pub(crate) fn new(window: &Window) -> Self {
        let error = EventListener::new(window, "error", move |event| {
            if let Some(event) = event.dyn_ref::<ErrorEvent>() {
                error_1(&format!("Fatal: {}", event.message()).into());
            }
        });
        let rejection = EventListener::new(window, "unhandledrejection", move |event| {
            if let Some(event) = event.dyn_ref::<PromiseRejectionEvent>() {
                error_2(&"Unhandled rejection:".into(), &event.reason());
            }
        });
        Self {
            _error: error,
            _rejection: rejection,
        }
    }
}
