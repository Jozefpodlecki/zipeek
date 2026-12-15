use crate::practice::session_store::PracticeSessionStore;
use zipeek_plugin_web::contexts::notifications::{use_notification_bus, use_notification_service};
use zipeek_services::database::DatabaseService;

use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use super::state::SessionState;
use zipeek_application::practice::session::CompletionDisposition;

#[hook]
pub fn use_history_finalization(
    session: UseReducerHandle<SessionState>,
    retry: u32,
    database: DatabaseService,
    store: PracticeSessionStore,
) -> UseStateHandle<Option<Result<CompletionDisposition, String>>> {
    let notifications = use_notification_bus().learning;
    let feedback = use_notification_service();
    let result = use_state(|| None::<Result<CompletionDisposition, String>>);
    let snapshot = session
        .snapshot
        .as_ref()
        .and_then(|value| value.as_ref().ok())
        .cloned();
    let key = snapshot
        .as_ref()
        .map(|saved| (saved.id.clone(), saved.current, saved.is_completed()));
    {
        let result = result.clone();
        use_effect_with((key, retry), move |_| {
            let active = Rc::new(Cell::new(true));
            result.set(None);
            if let Some(saved) = snapshot {
                let completed = saved.is_completed();
                if completed || (saved.submits_incrementally() && saved.current > 0) {
                    let result = result.clone();
                    let active_for_result = active.clone();
                    spawn_local(async move {
                        let outcome = if completed {
                            store
                                .finalize_history(&saved, database, &notifications)
                                .await
                                .map_err(|error| error.to_string())
                        } else {
                            store
                                .flush_history(saved.id.as_str(), database, &notifications)
                                .await
                                .map_err(|error| error.to_string())
                        };
                        if active_for_result.get() {
                            if completed {
                                result.set(Some(outcome));
                            } else if let Err(error) = outcome {
                                log::error!("Practice round submission failed: {error}");
                                feedback.error("Learning evidence could not be saved. Completed rounds are retained for retry.");
                                result.set(Some(Err(error)));
                            }
                        }
                    });
                }
            }
            move || active.set(false)
        });
    }
    result
}
