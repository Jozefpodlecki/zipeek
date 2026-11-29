use wasm_bindgen::JsCast;
use web_sys::{Element, KeyboardEvent};

pub(crate) struct KeyboardShortcut<'a> {
    event: &'a KeyboardEvent,
}

impl<'a> KeyboardShortcut<'a> {
    pub(crate) fn new(event: &'a KeyboardEvent) -> Option<Self> {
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

    pub(crate) fn key(&self) -> String {
        self.event.key()
    }

    pub(crate) fn prevent_default(&self) {
        self.event.prevent_default();
    }
}
