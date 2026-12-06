use super::super::{records::{HistoryDayRow, SectionPayload}, source::RecordedStatisticsSource};
use super::request_queue::LatestRequestQueue;
use super::state::{DashboardState, DashboardTab};
use crate::platform::service_hooks::use_database_service;
use crate::simulator::TaskPhase;
use std::{cell::Cell, rc::Rc};
use yew::prelude::*;
use zipeek_db::learning::queries::{HistoryFilter, HistoryWeek};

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
    let query = query.page_request();
    let snapshot = use_state(|| None::<(DashboardState, u64, Option<TaskPhase>, LoadState)>);
    let queue = use_mut_ref(LatestRequestQueue::default);
    {
        let snapshot = snapshot.clone();
        let source = RecordedStatisticsSource::new(cap_database_service);
        use_effect_with(
            (query.clone(), revision, phase),
            move |(query, revision, phase)| {
                let active = Rc::new(Cell::new(true));
                if !matches!(phase, Some(TaskPhase::Running | TaskPhase::Stopping)) {
                    let (query, revision, phase) = (query.clone(), *revision, *phase);
                    let pending = active.clone();
                    LatestRequestQueue::submit(queue, async move {
                        if !pending.get() {
                            return;
                        }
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
                previous == query || previous.same_history_scope(&query)
            } =>
        {
            LoadState::Refreshing(data.clone())
        }
        _ => LoadState::Loading,
    }
}

#[derive(Clone, PartialEq)]
pub enum CalendarLoadState {
    Loading,
    Failed(String),
    Ready(Rc<Vec<HistoryDayRow>>),
}

#[derive(Clone, PartialEq, Eq)]
struct CalendarRequest {
    days: u16,
    filter: HistoryFilter,
    week: HistoryWeek,
    revision: u64,
    refresh: u64,
    phase: Option<TaskPhase>,
}

#[hook]
pub fn use_history_calendar(
    query: &DashboardState,
    revision: u64,
    phase: Option<TaskPhase>,
) -> CalendarLoadState {
    let database = use_database_service();
    let queue = use_mut_ref(LatestRequestQueue::default);
    let snapshot = use_state(|| None::<(CalendarRequest, CalendarLoadState)>);
    let request = if query.tab == DashboardTab::History
        && !matches!(phase, Some(TaskPhase::Running | TaskPhase::Stopping))
    {
        query.week().map(|week| {
            let mut filter = query.history_filter.clone();
            filter.day = None;
            CalendarRequest {
                days: query.days,
                filter,
                week,
                revision,
                refresh: query.revision,
                phase,
            }
        })
    } else {
        None
    };
    {
        let source = RecordedStatisticsSource::new(database);
        let snapshot = snapshot.clone();
        use_effect_with(request.clone(), move |request| {
            let active = Rc::new(Cell::new(true));
            if let Some(request) = request.clone() {
                let pending = active.clone();
                LatestRequestQueue::submit(queue, async move {
                    if !pending.get() {
                        return;
                    }
                    let result = source.load_calendar(
                        request.days,
                        request.filter.clone(),
                        request.week.clone(),
                    ).await;
                    if pending.get() {
                        let state = match result {
                            Ok(rows) => CalendarLoadState::Ready(Rc::new(rows)),
                            Err(error) => CalendarLoadState::Failed(error),
                        };
                        snapshot.set(Some((request, state)));
                    }
                });
            }
            move || active.set(false)
        });
    }
    match (snapshot.as_ref(), request.as_ref()) {
        (Some((loaded, state)), Some(request)) if loaded == request => state.clone(),
        _ => CalendarLoadState::Loading,
    }
}
