use gloo::timers::callback::Interval;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::time::utc_now_ms;
use zipeek_db::learning::retention::HistoryPruneRequest;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;

use crate::{
    platform::service_hooks::use_database_service, practice::use_practice_session_store,
    settings::use_preferences,
};

#[function_component(BrowserHistoryRetention)]
pub fn browser_history_retention() -> Html {
    let database = use_database_service();
    let sessions = use_practice_session_store();
    let notifications = use_notification_bus();
    let policy = use_preferences().history_retention;
    use_effect_with((database, policy), move |(database, policy)| {
        let active = Rc::new(Cell::new(true));
        let busy = Rc::new(Cell::new(false));
        let database = database.clone();
        let policy = *policy;
        let pending = active.clone();
        let timer = (policy.enabled && !database.runtime().uses_native_database()).then(|| {
            Interval::new(30_000, move || {
                if busy.get()
                    || !sessions
                        .recoverable_sessions()
                        .is_ok_and(|inventory| !inventory.blocks_new_session())
                {
                    return;
                }
                let Some(now_ms) = utc_now_ms() else {
                    return;
                };
                busy.set(true);
                let database = database.clone();
                let sessions = sessions.clone();
                let notifications = notifications.learning.clone();
                let active = pending.clone();
                let busy = busy.clone();
                spawn_local(async move {
                    if !active.get() {
                        busy.set(false);
                        return;
                    }
                    let request = HistoryPruneRequest {
                        now_ms,
                        minimum_age_ms: policy.minimum_age.milliseconds(),
                        interval_ms: i64::from(policy.interval_minutes) * 60_000,
                        batch_size: policy.batch_size,
                    };
                    match sessions.prune_browser_history(database, request).await {
                        Ok(removed) if removed > 0 => notifications.publish(),
                        Ok(_) => {}
                        Err(error) => log::warn!("History cleanup failed: {error}"),
                    }
                    busy.set(false);
                });
            })
        });
        move || {
            active.set(false);
            drop(timer);
        }
    });
    Html::default()
}
