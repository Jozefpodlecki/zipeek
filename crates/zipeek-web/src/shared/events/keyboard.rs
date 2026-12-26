use wasm_bindgen::JsCast;
use web_sys::{Element, KeyboardEvent};

pub struct KeyboardShortcut<'a> {
    event: &'a KeyboardEvent,
}

impl<'a> KeyboardShortcut<'a> {
    pub fn new(event: &'a KeyboardEvent) -> Option<Self> {
        if event.repeat()
            || event.is_composing()
            || event.ctrl_key()
            || event.meta_key()
            || event.alt_key()
        {
            return None;
        }

        let target = event.target()?;
        if let Some(element) = target.dyn_ref::<Element>() {
            let ignored = element
                .closest(
                    "input, textarea, select, [contenteditable]:not([contenteditable='false']), [data-keyboard-shortcuts='ignore']",
                )
                .ok()
                .flatten()
                .is_some();
            if ignored {
                return None;
            }
        }

        Some(Self { event })
    }

    pub fn application_new_window(event: &'a KeyboardEvent, command_key: bool) -> Option<Self> {
        if event.default_prevented()
            || event.repeat()
            || event.is_composing()
            || event.alt_key()
            || event.shift_key()
            || !event.key().eq_ignore_ascii_case("n")
        {
            return None;
        }
        let modifier = if command_key {
            event.meta_key() && !event.ctrl_key()
        } else {
            event.ctrl_key() && !event.meta_key()
        };
        if !modifier {
            return None;
        }
        Some(Self { event })
    }

    pub fn key(&self) -> String {
        self.event.key()
    }

    pub fn prevent_default(&self) {
        self.event.prevent_default();
    }
}
