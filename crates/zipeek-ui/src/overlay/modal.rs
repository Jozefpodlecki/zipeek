use crate::listener::ScopedListener;
use web_sys::wasm_bindgen::JsCast;
use web_sys::{HtmlDialogElement, HtmlElement, EventTarget};
use yew::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum OverlayState {
    #[default]
    Open,
    Pending,
    Closing,
}

impl OverlayState {
    pub fn name(self) -> &'static str {
        match self { Self::Open => "open", Self::Pending => "pending", Self::Closing => "closing" }
    }

    pub fn blocked(self) -> bool { self != Self::Open }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModalFailure {
    Unavailable,
    ClosedUnexpectedly,
}


/// A mounted modal owns its browser top-layer lifetime. The consumer owns
/// whether it remains mounted and whether a dismissal request is accepted.
#[hook]
pub fn use_modal_dialog(
    dialog: NodeRef,
    initial_focus: NodeRef,
    on_dismiss: Callback<()>,
    on_failure: Callback<ModalFailure>,
) {
    // Listeners are installed once, but cancellation policy may change while
    // an asynchronous action is pending or an exit animation is running.
    let dismiss = use_mut_ref(|| on_dismiss.clone());
    *dismiss.borrow_mut() = on_dismiss;
    let failure = use_mut_ref(|| on_failure.clone());
    *failure.borrow_mut() = on_failure;
    use_effect_with((), move |_| {
        let dialog = dialog.cast::<HtmlDialogElement>();
        let document = dialog.as_ref().and_then(|dialog| dialog.owner_document());
        let previous = document.as_ref().and_then(|document| document.active_element())
            .and_then(|element| element.dyn_into::<HtmlElement>().ok());
        let mut listeners = Vec::new();
        let mut opened = false;
        if let Some(dialog) = &dialog {
            let target: EventTarget = dialog.clone().into();
            let cancel = { let dismiss = dismiss.clone(); ScopedListener::new(target.clone(), "cancel", false, move |event| {
                // Do not let Escape bypass the current consumer policy or
                // an Animato exit transition.
                event.prevent_default();
                let callback = dismiss.borrow().clone();
                callback.emit(());
            }) };
            let close = {
                let failure = failure.clone();
                ScopedListener::new(target, "close", false, move |_| {
                    let callback = failure.borrow().clone();
                    callback.emit(ModalFailure::ClosedUnexpectedly);
                })
            };
            if let (Some(cancel), Some(close)) = (cancel, close) {
                listeners.extend([cancel, close]);
                match dialog.show_modal() {
                    Ok(()) => {
                        opened = true;
                        if let Some(element) = initial_focus.cast::<HtmlElement>() { let _ = element.focus(); }
                    }
                    Err(error) => web_sys::console::error_1(&error),
                }
            }
        }
        if !opened {
            let callback = failure.borrow().clone();
            callback.emit(ModalFailure::Unavailable);
        }
        move || {
            // Closing during cleanup must never emit a second dismissal.
            drop(listeners);
            if opened {
                if let Some(dialog) = dialog { dialog.close(); }
                // Native dialogs normally restore focus themselves. Repair
                // focus only if unmount left it on the body (or nowhere),
                // not if a new modal or workflow has already claimed focus.
                let focus_lost = document.as_ref().is_some_and(|document| {
                    document.active_element().is_none_or(|element| element.tag_name() == "BODY")
                });
                if focus_lost {
                    if let Some(previous) = previous.filter(|element| element.is_connected()) { let _ = previous.focus(); }
                }
            }
        }
    });
}
