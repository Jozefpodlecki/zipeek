use super::CoursesWorld;
use crate::courses::MaterialPresentation;
use crate::courses::{
    state::{SET_PAGE_SIZE, WorldAction, WorldInventory, WorldState},
    use_material_repository,
};
use crate::platform::service_hooks::use_database_service;
use zipeek_plugin_web::contexts::notifications::{use_notification_bus, use_notification_service};
use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_application::operations::RequestScope;
use zipeek_core::material::Revision;
use zipeek_db::acquisition::AcquisitionOperation;

#[hook]
pub fn use_courses_world() -> CoursesWorld {
    let repository = use_material_repository();
    let personal = use_database_service();
    let notifications = use_notification_bus();
    let feedback = use_notification_service();
    let state = use_reducer_eq(WorldState::default);
    let launched = use_mut_ref(BTreeMap::<Revision, RequestScope>::new);
    {
        let state = state.clone();
        let launched = launched.clone();
        use_effect_with((repository.clone(), personal.clone()), move |_| {
            state.dispatch(WorldAction::Initialize);
            move || {
                for scope in launched.borrow().values() {
                    scope.close();
                }
            }
        });
    }
    {
        let state = state.clone();
        let request = state.inventory.request();
        use_effect_with(
            (repository.clone(), request),
            move |(repository, request)| {
                let active = Rc::new(Cell::new(true));
                if let Some(revision) = *request {
                    let task_active = active.clone();
                    let repository = repository.clone();
                    spawn_local(async move {
                        let result = async {
                            let regions = repository.world_regions().await?;
                            let features = repository.world_inventory().await?;
                            let links = repository.world_set_links().await?;
                            WorldInventory::new(regions, features, links)
                        }
                        .await
                        .map_err(Into::into);
                        if task_active.get() {
                            state.dispatch(WorldAction::Inventory(revision, result));
                        }
                    });
                }
                move || active.set(false)
            },
        );
    }
    {
        let state = state.clone();
        let request = state.ownership.request();
        use_effect_with((personal.clone(), request), move |(personal, request)| {
            let active = Rc::new(Cell::new(true));
            if let Some(revision) = *request {
                let task_active = active.clone();
                let personal = personal.clone();
                spawn_local(async move {
                    let result = personal
                        .material_acquisitions(AcquisitionOperation::List)
                        .await
                        .map(|rows| {
                            rows.into_iter()
                                .map(|row| row.set_id)
                                .collect::<BTreeSet<_>>()
                        })
                        .map_err(Into::into);
                    if task_active.get() {
                        state.dispatch(WorldAction::Ownership(revision, result));
                    }
                });
            }
            move || active.set(false)
        });
    }
    {
        let state = state.clone();
        let request = state.catalogue.pending().cloned();
        use_effect_with(
            (repository.clone(), request),
            move |(repository, request)| {
                let active = Rc::new(Cell::new(true));
                if let Some(request) = request.clone() {
                    let task_active = active.clone();
                    let repository = repository.clone();
                    spawn_local(async move {
                        let result = repository
                            .feature_sets(&request.feature, request.page.offset(), SET_PAGE_SIZE)
                            .await
                            .map_err(Into::into);
                        if task_active.get() {
                            state.dispatch(WorldAction::Catalogue(request, result));
                        }
                    });
                }
                move || active.set(false)
            },
        );
    }
    {
        let state = state.clone();
        let requests = state.pending_acquisitions();
        let notifications = notifications.materials.clone();
        use_effect_with(
            (repository, personal, requests, feedback),
            move |(repository, personal, requests, feedback)| {
                let mut started = launched.borrow_mut();
                started.retain(|revision, scope| {
                    let retained = requests.iter().any(|request| &request.revision == revision);
                    if !retained {
                        scope.close();
                    }
                    retained
                });
                for request in requests {
                    if started.contains_key(&request.revision) {
                        continue;
                    }
                    let scope = RequestScope::default();
                    let ticket = scope.begin();
                    started.insert(request.revision, scope);
                    let repository = repository.clone();
                    let personal = personal.clone();
                    let request = request.clone();
                    let state = state.clone();
                    let notifications = notifications.clone();
                    let feedback = feedback.clone();
                    spawn_local(async move {
                        let result = match repository.acquire_set(&personal, &request.set).await {
                            Ok(receipt) => {
                                let presentation = MaterialPresentation::for_kind(receipt.set.kind);
                                notifications.publish();
                                feedback.success(format!(
                                    "{} added to your {}",
                                    receipt.set.title, presentation.collection
                                ));
                                Ok(receipt
                                    .owned
                                    .into_iter()
                                    .map(|row| row.set_id)
                                    .collect::<BTreeSet<_>>())
                            }
                            Err(error) => {
                                log::warn!("Could not acquire material {}: {error}", request.set);
                                feedback.error("Could not acquire material set");
                                Err(error.into())
                            }
                        };
                        if ticket.complete() {
                            state.dispatch(WorldAction::Acquired(request, result));
                        }
                    });
                }
                || ()
            },
        );
    }
    CoursesWorld(state)
}
