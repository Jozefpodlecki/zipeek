use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{Storage, StorageEvent, Window};

pub struct StorageEvents {
    _listener: EventListener,
}

impl StorageEvents {
    pub fn subscribe(
        window: &Window,
        storage: &Storage,
        on_change: impl Fn(Option<&str>) + 'static,
    ) -> Self {
        let storage = storage.clone();
        let listener = EventListener::new(window, "storage", move |event| {
            let Some(event) = event.dyn_ref::<StorageEvent>() else {
                return;
            };
            if event.storage_area().is_some_and(|area| area == storage) {
                on_change(event.key().as_deref());
            }
        });
        Self {
            _listener: listener,
        }
    }
}
