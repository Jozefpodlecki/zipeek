use crate::platform::service_hooks::use_database_service;
use crate::shared::notifications::use_notification_bus;
use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use super::CharacterSetRepository;
use super::CharacterStudySet;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::hooks::use_database_status;
use crate::simulator::SimulatorTaskContext;

#[hook]
pub fn use_character_set_repository() -> CharacterSetRepository {
    CharacterSetRepository::new(
        use_database_service(),
        crate::courses::use_material_repository(),
    )
}

#[hook]
pub fn use_character_study_sets() -> UseStateHandle<Option<Result<Vec<CharacterStudySet>, String>>>
{
    let repository = use_character_set_repository();
    let cap_notifications = use_notification_bus();
    let database_status = use_database_status();
    let phase = use_context::<SimulatorTaskContext>().map(|context| context.state.phase);
    let state = use_state(|| None);
    let revision = use_state(|| 0u32);

    {
        let revision = revision.clone();
        let notifications = cap_notifications.materials.clone();
        use_effect_with((), move |_| {
            let subscription = notifications.subscribe(move || {
                revision.set(revision.wrapping_add(1));
            });
            move || drop(subscription)
        });
    }

    {
        let state = state.clone();
        let repository = repository.clone();
        use_effect_with(
            (database_status, phase, *revision),
            move |(status, _, _)| {
                let alive = Rc::new(Cell::new(true));
                match status {
                    DatabaseStatus::Ready(_) => {
                        let active = alive.clone();
                        let state = state.clone();
                        state.set(None);
                        spawn_local(async move {
                            let result = repository.read().await.map_err(|error| error.to_string());
                            if active.get() {
                                state.set(Some(result));
                            }
                        });
                    }
                    DatabaseStatus::Failed(error) => state.set(Some(Err(error.to_string()))),
                    DatabaseStatus::Loading => state.set(None),
                }
                move || alive.set(false)
            },
        );
    }

    state
}
