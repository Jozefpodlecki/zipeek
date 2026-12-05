use super::super::{records::SectionPayload, source::RecordedStatisticsSource};
use super::state::DashboardState;
use crate::platform::service_hooks::use_database_service;
use crate::simulator::TaskPhase;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

#[derive(Clone, PartialEq)]
pub enum LoadState {
    Loading,
    Failed(String),
    Ready(Rc<SectionPayload>),
    Refreshing(Rc<SectionPayload>),
}

#[hook]
pub fn use_statistics(query: DashboardState, revision: u64, phase: Option<TaskPhase>) -> LoadState {
    let cap_database_service = use_database_service();
    let snapshot = use_state(|| None::<(DashboardState, u64, Option<TaskPhase>, LoadState)>);
    {
        let snapshot = snapshot.clone();
        let source = RecordedStatisticsSource::new(cap_database_service.clone());
        use_effect_with(
            (query.clone(), revision, phase),
            move |(query, revision, phase)| {
                let active = Rc::new(Cell::new(true));

                if !matches!(phase, Some(TaskPhase::Running | TaskPhase::Stopping)) {
                    let (query, revision, phase) = (query.clone(), *revision, *phase);
                    let pending = active.clone();
                    spawn_local(async move {
                        let result = source.load(&query).await;
                        if pending.get() {
                            let state = match result {
                                Ok(data) => LoadState::Ready(Rc::new(data)),
                                Err(error) => LoadState::Failed(error),
                            };
                            snapshot.set(Some((query, revision, phase, state)));
                        }
                    });
                }
                move || active.set(false)
            },
        );
    }
    match snapshot.as_ref() {
        Some((loaded_query, loaded_revision, loaded_phase, state))
            if *loaded_query == query && *loaded_revision == revision && *loaded_phase == phase =>
        {
            state.clone()
        }
        Some((loaded_query, _, _, LoadState::Ready(data)))
            if !matches!(phase, Some(TaskPhase::Running | TaskPhase::Stopping)) && {
                let mut previous = loaded_query.clone();
                previous.revision = query.revision;
                previous == query
            } =>
        {
            LoadState::Refreshing(data.clone())
        }
        _ => LoadState::Loading,
    }
}
