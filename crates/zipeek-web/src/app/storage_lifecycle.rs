use std::{cell::Cell, rc::Rc};

use gloo::{events::EventListener, timers::callback::Interval};
use web_sys::{Document, Window};
use yew::prelude::*;

use crate::platform::storage::{reload_for_onboarding};
use zipeek_browser::storage::{StorageGeneration, StorageGenerationError};

const CHECK_INTERVAL_MS: u32 = 1_000;

#[derive(Clone, PartialEq, Eq)]
pub enum StorageLifecycle {
    Ready,
    Reloading,
    Unavailable(String),
}

#[hook]
pub fn use_storage_lifecycle(
    window: Window,
    document: Document,
    generation: Option<StorageGeneration>,
) -> StorageLifecycle {
    let state = use_state_eq(|| StorageLifecycle::Ready);
    {
        let state = state.clone();
        use_effect_with(generation, move |generation| {
            let listeners = generation.as_ref().map(|generation| {
                let generation = generation.clone();
                let reloading = Rc::new(Cell::new(false));
                let observed_window = window.clone();
                let check = Callback::from(move |()| {
                    if reloading.get() {
                        return;
                    }
                    match generation.ensure_current() {
                        Ok(()) => state.set(StorageLifecycle::Ready),
                        Err(StorageGenerationError::Changed) => {
                            state.set(StorageLifecycle::Reloading);
                            reloading.set(true);
                            if let Err(error) = reload_for_onboarding(&observed_window) {
                                reloading.set(false);
                                state.set(StorageLifecycle::Unavailable(error.to_string()));
                            }
                        }
                        Err(error) => {
                            state.set(StorageLifecycle::Unavailable(error.to_string()));
                        }
                    }
                });
                let storage = EventListener::new(&window, "storage", {
                    let check = check.clone();
                    move |_| check.emit(())
                });
                let focus = EventListener::new(&window, "focus", {
                    let check = check.clone();
                    move |_| check.emit(())
                });
                let pageshow = EventListener::new(&window, "pageshow", {
                    let check = check.clone();
                    move |_| check.emit(())
                });
                let visibility = EventListener::new(&document, "visibilitychange", {
                    let check = check.clone();
                    let document = document.clone();
                    move |_| {
                        if !document.hidden() {
                            check.emit(());
                        }
                    }
                });
                check.emit(());
                let interval = Interval::new(CHECK_INTERVAL_MS, move || {
                    if !document.hidden() {
                        check.emit(());
                    }
                });
                (storage, focus, pageshow, visibility, interval)
            });
            move || drop(listeners)
        });
    }
    (*state).clone()
}
