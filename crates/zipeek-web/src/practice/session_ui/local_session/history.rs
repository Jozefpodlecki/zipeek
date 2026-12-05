use crate::practice::session_store::PracticeSessionStore;
use zipeek_services::database::DatabaseService;

use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use web_sys::Storage;
use yew::prelude::*;

use super::state::SessionState;

use crate::practice::history as practice_history;
use crate::practice::history::CompletionDisposition;

#[hook]
pub fn use_history_finalization(
    session: UseReducerHandle<SessionState>,
    retry: u32,
    storage: Storage,
    database: DatabaseService,
    store: PracticeSessionStore,
) -> UseStateHandle<Option<Result<CompletionDisposition, String>>> {
    let notifications = crate::shared::notifications::use_notification_bus().learning;
    let result = use_state(|| None::<Result<CompletionDisposition, String>>);
    {
        let result = result.clone();
        use_effect_with((session.snapshot.clone(), retry), move |(snapshot, _)| {
            let active = Rc::new(Cell::new(true));
            result.set(None);
            if let Some(Ok(saved)) = snapshot {
                if saved.is_completed() {
                    let saved = saved.clone();
                    let result = result.clone();
                    let active_for_result = active.clone();
                    spawn_local(async move {
                        let outcome = practice_history::finalize_completed(
                            storage,
                            database,
                            saved,
                            &store,
                            &notifications,
                        )
                        .await;
                        if active_for_result.get() {
                            result.set(Some(outcome));
                        }
                    });
                }
            }
            move || active.set(false)
        });
    }
    result
}
