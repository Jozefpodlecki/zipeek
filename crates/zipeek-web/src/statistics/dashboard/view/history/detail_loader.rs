use super::super::super::source::RecordedStatisticsSource;
use zipeek_application::statistics::HistoryEntry;
use super::super::request_queue::LatestRequestQueue;
use crate::platform::service_hooks::use_database_service;
use std::{cell::Cell, rc::Rc};
use yew::prelude::*;
use zipeek_pedagogy::learning::LearningEvent;

#[derive(Clone, PartialEq)]
pub enum DetailLoadState {
    Loading,
    Failed(String),
    Ready(Rc<LearningEvent>),
}

#[hook]
pub fn use_history_detail(
    entry: Option<HistoryEntry>,
    revision: u64,
    refresh: u64,
) -> DetailLoadState {
    let database = use_database_service();
    let queue = use_mut_ref(LatestRequestQueue::default);
    let snapshot = use_state(|| None::<(HistoryEntry, u64, u64, DetailLoadState)>);
    {
        let snapshot = snapshot.clone();
        let source = RecordedStatisticsSource::new(database);
        use_effect_with(
            (entry.clone(), revision, refresh),
            move |(entry, revision, refresh)| {
                let active = Rc::new(Cell::new(true));
                if let Some(entry) = entry.clone() {
                    let pending = active.clone();
                    let (revision, refresh) = (*revision, *refresh);
                    LatestRequestQueue::submit(queue, async move {
                        if !pending.get() {
                            return;
                        }
                        let result = source.load_history_detail(&entry).await;
                        if pending.get() {
                            let state = match result {
                                Ok(event) => DetailLoadState::Ready(event),
                                Err(error) => DetailLoadState::Failed(error),
                            };
                            snapshot.set(Some((entry, revision, refresh, state)));
                        }
                    });
                }
                move || active.set(false)
            },
        );
    }
    match (snapshot.as_ref(), entry.as_ref()) {
        (Some((loaded, loaded_revision, loaded_refresh, state)), Some(entry))
            if loaded == entry && *loaded_revision == revision && *loaded_refresh == refresh =>
        {
            state.clone()
        }
        _ => DetailLoadState::Loading,
    }
}
