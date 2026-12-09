use crate::platform::service_hooks::use_database_service;
use crate::platform::storage::use_local_storage;
use crate::practice::history::discard_saved;
use crate::practice::session_store::inventory::PracticeSessionInventory;
use crate::practice::session_store::{PracticeSessionError, PracticeSessionStore};
use crate::shared::notifications::use_notification_bus;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use super::session_recovery::PracticeSessionRecovery;

#[derive(Properties)]
pub struct RecoveryControllerProps {
    pub inventory: Rc<Result<PracticeSessionInventory, PracticeSessionError>>,
    pub store: PracticeSessionStore,
    pub on_refresh: Callback<()>,
}

impl PartialEq for RecoveryControllerProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.inventory, &other.inventory)
            && self.store == other.store
            && self.on_refresh == other.on_refresh
    }
}

#[function_component(RecoveryController)]
pub fn recovery_controller(props: &RecoveryControllerProps) -> Html {
    let storage = use_local_storage();
    let database = use_database_service();
    let learning_notifications = use_notification_bus().learning;
    let blocked_feedback = use_state(|| None::<String>);
    let inventory_result = props.inventory.as_ref();
    let existing = inventory_result
        .as_ref()
        .ok()
        .and_then(|inventory| inventory.sessions.first());
    let has_invalid_records = inventory_result
        .as_ref()
        .is_ok_and(|inventory| inventory.invalid_records > 0);
    let warning = if let Some(message) = &*blocked_feedback {
        Some(message.clone())
    } else {
        match inventory_result {
            Ok(inventory) if inventory.invalid_records > 0 => Some(format!(
                "{} saved session(s) are no longer compatible.",
                inventory.invalid_records,
            )),
            Err(error) => Some(format!(
                "Could not check saved Practice sessions: {error:?}"
            )),
            _ => None,
        }
    };
    let on_retry_session_inventory = {
        let refresh = props.on_refresh.clone();
        let blocked_feedback = blocked_feedback.clone();
        Callback::from(move |_: MouseEvent| {
            blocked_feedback.set(None);
            refresh.emit(());
        })
    };
    let on_discard_session = {
        let store = props.store.clone();
        let refresh = props.on_refresh.clone();
        let blocked_feedback = blocked_feedback.clone();
        let expected = existing.cloned();
        Callback::from(move |(): ()| {
            let Some(expected) = expected.clone() else {
                return;
            };
            let store = store.clone();
            let refresh = refresh.clone();
            let blocked_feedback = blocked_feedback.clone();
            let storage = storage.clone();
            let database = database.clone();
            let learning_notifications = learning_notifications.clone();
            spawn_local(async move {
                match discard_saved(
                    storage,
                    database,
                    &expected,
                    &store,
                    &learning_notifications,
                )
                .await
                {
                    Ok(()) => {
                        blocked_feedback.set(None);
                    }
                    Err(error) => blocked_feedback
                        .set(Some(format!("Could not remove the saved session: {error}"))),
                }
                refresh.emit(());
            });
        })
    };
    let on_clear_invalid_records = {
        let store = props.store.clone();
        let refresh = props.on_refresh.clone();
        let blocked_feedback = blocked_feedback.clone();
        Callback::from(move |_: MouseEvent| {
            let store = store.clone();
            let refresh = refresh.clone();
            let blocked_feedback = blocked_feedback.clone();
            spawn_local(async move {
                match store.clear_invalid_sessions().await {
                    Ok(_) => {
                        blocked_feedback.set(None);
                        refresh.emit(());
                    }
                    Err(error) => {
                        blocked_feedback
                            .set(Some(format!("Could not discard saved sessions: {error:?}")));
                    }
                }
            });
        })
    };
    html! {
        <PracticeSessionRecovery
            session={existing.cloned()}
            warning={warning}
            has_invalid_records={has_invalid_records}
            on_retry={on_retry_session_inventory}
            on_discard_session={on_discard_session}
            on_clear_invalid_records={on_clear_invalid_records}
        />
    }
}
