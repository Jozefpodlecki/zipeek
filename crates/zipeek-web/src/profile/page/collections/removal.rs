use crate::shared::ui::ConfirmationIntent;
use crate::courses::use_material_repository;
use crate::platform::service_hooks::use_database_service;
use zipeek_plugin_web::contexts::notifications::*;
use crate::shared::ui::ConfirmationDialog;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_core::material::MaterialSet;

pub struct AcquisitionRemoval {
    pub request: Callback<MaterialSet>,
    pub pending: bool,
    pub dialog: Html,
}

#[hook]
pub fn use_acquisition_removal() -> AcquisitionRemoval {
    let repository = use_material_repository();
    let personal = use_database_service();
    let bus = use_notification_bus();
    let notifications = use_notification_service();
    let removing = use_state_eq(|| None::<MaterialSet>);
    let pending = use_state_eq(|| false);
    let admitted = use_mut_ref(|| false);
    let request = {
        let removing = removing.clone();
        let admitted = admitted.clone();
        Callback::from(move |set: MaterialSet| {
            if !*admitted.borrow() {
                removing.set(Some(set));
            }
        })
    };
    let cancel_remove = {
        let removing = removing.clone();
        Callback::from(move |()| removing.set(None))
    };
    let confirm_remove = {
        let removing = removing.clone();
        let pending = pending.clone();
        let admitted = admitted.clone();
        let repository = repository.clone();
        let personal = personal.clone();
        let bus = bus.clone();
        let notifications = notifications.clone();
        Callback::from(move |()| {
            if *admitted.borrow() {
                return;
            }
            let Some(set) = removing.as_ref().cloned() else {
                return;
            };
            *admitted.borrow_mut() = true;
            pending.set(true);
            removing.set(None);
            let (repository, personal, bus, notifications, pending, admitted) = (
                repository.clone(),
                personal.clone(),
                bus.clone(),
                notifications.clone(),
                pending.clone(),
                admitted.clone(),
            );
            spawn_local(async move {
                match repository.remove_acquisition(&personal, &set.id).await {
                    Ok(()) => {
                        bus.materials.publish();
                        notifications.success("Collection removed");
                    }
                    Err(error) => {
                        log::warn!("Could not remove collection {}: {error}", set.id);
                        notifications.error("Could not remove collection");
                    }
                }
                *admitted.borrow_mut() = false;
                pending.set(false);
            });
        })
    };
    let dialog = removing.as_ref().map(|set| html! {
        <ConfirmationDialog
            intent={ConfirmationIntent::Destructive}
            title="Remove acquired collection?"
            description={format!("Remove '{}' from your collections? Its contents and learning history will be preserved.", set.title)}
            confirm_label="Remove collection"
            on_cancel={cancel_remove}
            on_confirm={confirm_remove}
        />
    }).unwrap_or_default();
    AcquisitionRemoval {
        request,
        pending: *pending,
        dialog,
    }
}
