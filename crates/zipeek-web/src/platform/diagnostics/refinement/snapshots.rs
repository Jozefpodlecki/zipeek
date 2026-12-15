use std::{cell::Cell, rc::Rc};

use gloo::timers::future::TimeoutFuture;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_db::refinement::QueueStatus;
use zipeek_services::refinement::{RefinementService, SourceStatus};

const SNAPSHOT_INTERVAL_MS: u32 = 2_500;

#[derive(Clone, PartialEq, Eq)]
pub struct Snapshot<T> {
    value: Option<T>,
    error: Option<String>,
}

impl<T> Default for Snapshot<T> {
    fn default() -> Self {
        Self {
            value: None,
            error: None,
        }
    }
}

impl<T: Clone> Snapshot<T> {
    pub fn value(&self) -> Option<&T> {
        self.value.as_ref()
    }

    pub fn error(&self) -> Option<&String> {
        self.error.as_ref()
    }

    fn receive(&self, result: Result<T, String>) -> Self {
        match result {
            Ok(value) => Self {
                value: Some(value),
                error: None,
            },
            Err(error) => Self {
                value: self.value.clone(),
                error: Some(error),
            },
        }
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct RefinementSnapshots {
    pub queue: Snapshot<QueueStatus>,
    pub source: Snapshot<SourceStatus>,
}

#[hook]
pub fn use_refinement_snapshots(
    service: RefinementService,
    queue_requested: bool,
    source_requested: bool,
) -> RefinementSnapshots {
    let queue = use_state_eq(Snapshot::<QueueStatus>::default);
    let source = use_state_eq(Snapshot::<SourceStatus>::default);
    {
        let service = service.clone();
        let queue = queue.clone();
        use_effect_with(queue_requested, move |requested| {
            let cancelled = Rc::new(Cell::new(false));
            if *requested {
                let active = cancelled.clone();
                spawn_local(async move {
                    let mut snapshot = Snapshot::default();
                    while !active.get() {
                        let result = service
                            .status()
                            .await
                            .map_err(|error| error.to_string())
                            .and_then(|status| {
                                status.queue.ok_or_else(|| {
                                    status.queue_error.unwrap_or_else(|| {
                                        "Native queue status unavailable".into()
                                    })
                                })
                            });
                        if active.get() {
                            break;
                        }
                        snapshot = snapshot.receive(result);
                        queue.set(snapshot.clone());
                        TimeoutFuture::new(SNAPSHOT_INTERVAL_MS).await;
                    }
                });
            } else {
                queue.set(Snapshot::default());
            }
            move || cancelled.set(true)
        });
    }
    {
        let source = source.clone();
        use_effect_with(source_requested, move |requested| {
            let cancelled = Rc::new(Cell::new(false));
            if *requested {
                let active = cancelled.clone();
                spawn_local(async move {
                    let mut snapshot = Snapshot::default();
                    while !active.get() {
                        let result = service.sources().await.map_err(|error| error.to_string());
                        if active.get() {
                            break;
                        }
                        snapshot = snapshot.receive(result);
                        source.set(snapshot.clone());
                        TimeoutFuture::new(SNAPSHOT_INTERVAL_MS).await;
                    }
                });
            } else {
                source.set(Snapshot::default());
            }
            move || cancelled.set(true)
        });
    }
    RefinementSnapshots {
        queue: (*queue).clone(),
        source: (*source).clone(),
    }
}
