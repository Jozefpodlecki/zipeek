use web_sys::wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{Event, EventTarget};

/// A listener belongs to its component effect. Removal precedes closure drop.
pub struct ScopedListener {
    target: EventTarget,
    name: &'static str,
    capture: bool,
    callback: Closure<dyn FnMut(Event)>,
}

impl ScopedListener {
    pub fn new(
        target: EventTarget,
        name: &'static str,
        capture: bool,
        callback: impl FnMut(Event) + 'static,
    ) -> Option<Self> {
        let callback = Closure::wrap(Box::new(callback) as Box<dyn FnMut(Event)>);
        match target.add_event_listener_with_callback_and_bool(
            name,
            callback.as_ref().unchecked_ref(),
            capture,
        ) {
            Ok(()) => Some(Self { target, name, capture, callback }),
            Err(error) => {
                web_sys::console::error_1(&error);
                None
            }
        }
    }
}

impl Drop for ScopedListener {
    fn drop(&mut self) {
        if let Err(error) = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.as_ref().unchecked_ref(),
            self.capture,
        ) {
            web_sys::console::error_1(&error);
        }
    }
}
