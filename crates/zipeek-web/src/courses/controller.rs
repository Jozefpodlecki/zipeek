use std::{cell::Cell, collections::BTreeSet, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_core::material::{MaterialSetId, WorldFeatureId};
use zipeek_db::acquisition::AcquisitionOperation;

use super::{
    state::{WorldAction, WorldInventory, WorldState},
    use_material_repository,
};
use crate::platform::service_hooks::use_database_service;

#[derive(Clone)]
pub struct CoursesWorld {
    pub state: UseReducerHandle<WorldState>,
    pub select: Callback<Option<WorldFeatureId>>,
    pub acquire: Callback<MaterialSetId>,
    pub retry: Callback<MouseEvent>,
}

#[hook]
pub fn use_courses_world() -> CoursesWorld {
    let repository = use_material_repository();
    let personal = use_database_service();
    let notifications = crate::shared::notifications::use_notification_bus();
    let state = use_reducer(WorldState::default);
    let retry = use_state(|| 0_u64);
    let epoch = use_mut_ref(|| 0_u64);
    let mounted = use_mut_ref(|| true);
    {
        let epoch = epoch.clone();
        let state = state.clone();
        use_effect_with(repository.clone(), move |_| {
            let request = epoch.borrow().wrapping_add(1);
            *epoch.borrow_mut() = request;
            state.dispatch(WorldAction::Select(request, None));
            || ()
        });
    }
    {
        let mounted = mounted.clone();
        use_effect_with((), move |_| {
            *mounted.borrow_mut() = true;
            move || *mounted.borrow_mut() = false
        });
    }
    {
        let state = state.clone();
        let personal = personal.clone();
        use_effect_with((repository.clone(), *retry), move |(repository, _)| {
            let repository = repository.clone();
            let cancelled = Rc::new(Cell::new(false));
            let task_cancelled = cancelled.clone();
            state.dispatch(WorldAction::Loading);
            spawn_local(async move {
                let result = async {
                    let regions = repository.world_regions().await?;
                    let features = repository.world_inventory().await?;
                    let links = repository.world_set_links().await?;
                    Ok::<_, crate::platform::database::queries::DbError>(WorldInventory {
                        regions,
                        features,
                        links,
                    })
                }
                .await
                .map_err(|error| error.to_string());
                if task_cancelled.get() {
                    return;
                }
                state.dispatch(WorldAction::Inventory(result));
                let acquired = personal
                    .material_acquisitions(AcquisitionOperation::List)
                    .await
                    .map(|rows| {
                        rows.into_iter()
                            .map(|row| row.set_id)
                            .collect::<BTreeSet<_>>()
                    })
                    .map_err(|error| error.to_string());
                if !task_cancelled.get() {
                    state.dispatch(WorldAction::Acquisitions(acquired));
                }
            });
            move || cancelled.set(true)
        });
    }
    let select = {
        let state = state.clone();
        let repository = repository.clone();
        let mounted = mounted.clone();
        Callback::from(move |feature: Option<WorldFeatureId>| {
            let request = epoch.borrow().wrapping_add(1);
            *epoch.borrow_mut() = request;
            state.dispatch(WorldAction::Select(request, feature.clone()));
            if let Some(feature) = feature {
                let state = state.clone();
                let repository = repository.clone();
                let mounted = mounted.clone();
                spawn_local(async move {
                    let result = repository
                        .feature_sets(&feature)
                        .await
                        .map_err(|error| error.to_string());
                    if *mounted.borrow() {
                        state.dispatch(WorldAction::Details(request, result));
                    }
                });
            }
        })
    };
    let acquire = {
        let state = state.clone();
        let notifications = notifications.materials.clone();
        Callback::from(move |id: MaterialSetId| {
            if state.acquiring.contains(&id) {
                return;
            }
            state.dispatch(WorldAction::Acquiring(id.clone()));
            let state = state.clone();
            let repository = repository.clone();
            let personal = personal.clone();
            let mounted = mounted.clone();
            let notifications = notifications.clone();
            spawn_local(async move {
                let result = repository
                    .acquire_set(&personal, &id)
                    .await
                    .map(|rows| {
                        rows.into_iter()
                            .map(|row| row.set_id)
                            .collect::<BTreeSet<_>>()
                    })
                    .map_err(|error| error.to_string());
                if result.is_ok() {
                    notifications.publish();
                }
                if *mounted.borrow() {
                    state.dispatch(WorldAction::Acquired(id, result));
                }
            });
        })
    };
    let on_retry = Callback::from(move |_: MouseEvent| retry.set((*retry).wrapping_add(1)));
    CoursesWorld {
        state,
        select,
        acquire,
        retry: on_retry,
    }
}
