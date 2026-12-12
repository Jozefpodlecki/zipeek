use futures::channel::oneshot;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, Document, Event, File, HtmlInputElement};

#[derive(Debug, thiserror::Error)]
pub enum BrowserFilePickerError {
    #[error("Cannot create file picker: {0:?}")]
    Create(JsValue),
    #[error("File picker unavailable")]
    Unavailable,
    #[error("File picker cancelled")]
    Cancelled,
    #[error("File text unavailable")]
    TextUnavailable,
    #[error("Browser API operation failed: {0:?}")]
    Browser(JsValue),
}

impl From<JsValue> for BrowserFilePickerError {
    fn from(value: JsValue) -> Self {
        Self::Browser(value)
    }
}

struct PickerListeners {
    input: HtmlInputElement,
    change: Closure<dyn FnMut(Event)>,
    cancel: Closure<dyn FnMut(Event)>,
}

impl Drop for PickerListeners {
    fn drop(&mut self) {
        let _ = self
            .input
            .remove_event_listener_with_callback("change", self.change.as_ref().unchecked_ref());
        let _ = self
            .input
            .remove_event_listener_with_callback("cancel", self.cancel.as_ref().unchecked_ref());
    }
}

pub async fn pick_file(
    document: &Document,
    accept: &str,
) -> Result<Option<File>, BrowserFilePickerError> {
    let input: HtmlInputElement = document
        .create_element("input")
        .map_err(BrowserFilePickerError::Create)?
        .dyn_into()
        .map_err(|_| BrowserFilePickerError::Unavailable)?;
    input.set_type("file");
    input.set_accept(accept);
    let (sender, receiver) = oneshot::channel();
    let pending = Rc::new(RefCell::new(Some(sender)));
    let chosen_input = input.clone();
    let change_sender = pending.clone();
    let change = Closure::wrap(Box::new(move |_: Event| {
        let file = chosen_input.files().and_then(|files| files.get(0));
        if let Some(sender) = change_sender.borrow_mut().take() {
            let _ = sender.send(file);
        }
    }) as Box<dyn FnMut(Event)>);
    let cancel = Closure::wrap(Box::new(move |_: Event| {
        if let Some(sender) = pending.borrow_mut().take() {
            let _ = sender.send(None);
        }
    }) as Box<dyn FnMut(Event)>);
    let listeners = PickerListeners {
        input,
        change,
        cancel,
    };
    listeners
        .input
        .add_event_listener_with_callback("change", listeners.change.as_ref().unchecked_ref())?;
    listeners
        .input
        .add_event_listener_with_callback("cancel", listeners.cancel.as_ref().unchecked_ref())?;
    listeners.input.click();
    let result = receiver
        .await
        .map_err(|_| BrowserFilePickerError::Cancelled);
    let change_cleanup = listeners
        .input
        .remove_event_listener_with_callback("change", listeners.change.as_ref().unchecked_ref());
    let cancel_cleanup = listeners
        .input
        .remove_event_listener_with_callback("cancel", listeners.cancel.as_ref().unchecked_ref());
    change_cleanup?;
    cancel_cleanup?;
    result
}

pub async fn read_file_text(file: &File) -> Result<String, BrowserFilePickerError> {
    let blob: &Blob = file.unchecked_ref();
    JsFuture::from(blob.text())
        .await?
        .as_string()
        .ok_or(BrowserFilePickerError::TextUnavailable)
}
