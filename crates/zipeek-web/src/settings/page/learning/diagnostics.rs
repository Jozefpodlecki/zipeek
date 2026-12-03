use crate::platform::browser::{use_browser_document, use_browser_window};
use js_sys::Reflect;

use futures::future::{AbortHandle, Abortable};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::status::{StatusKind, StatusNotice};
use zipeek_browser::pedagogy_worker::inspect_worker;

#[derive(Clone, PartialEq)]
enum WorkerCheck {
    NotChecked,
    Checking,
    Available(String),
    Failed(String),
}

fn describe_error(error: JsValue) -> String {
    Reflect::get(&error, &JsValue::from_str("message"))
        .ok()
        .and_then(|value| value.as_string())
        .or_else(|| error.as_string())
        .unwrap_or_else(|| "Worker check failed".to_owned())
}

#[function_component(LearningDiagnostics)]
pub(super) fn learning_diagnostics() -> Html {
    let status = use_state(|| WorkerCheck::NotChecked);
    let mounted = use_mut_ref(|| true);
    let in_flight = use_mut_ref(|| false);
    let pending = use_mut_ref(|| None::<AbortHandle>);
    {
        let mounted = mounted.clone();
        let pending = pending.clone();
        use_effect_with((), move |_| {
            move || {
                *mounted.borrow_mut() = false;
                if let Some(pending) = pending.borrow_mut().take() {
                    pending.abort();
                }
            }
        });
    }
    let on_check = {
        let pending = pending.clone();
        let cap_document = use_browser_document();
        let cap_window = use_browser_window();
        let status = status.clone();
        let mounted = mounted.clone();
        let in_flight = in_flight.clone();
        Callback::from(move |_: MouseEvent| {
            if *in_flight.borrow() || !*mounted.borrow() {
                return;
            }
            *in_flight.borrow_mut() = true;
            status.set(WorkerCheck::Checking);
            let status = status.clone();
            let mounted = mounted.clone();
            let in_flight = in_flight.clone();
            let window = cap_window.clone();
            let document = cap_document.clone();
            let (abort, registration) = AbortHandle::new_pair();
            *pending.borrow_mut() = Some(abort);
            let pending = pending.clone();
            spawn_local(async move {
                let outcome = Abortable::new(
                    inspect_worker(&window, &document),
                    registration,
                )
                .await;
                pending.borrow_mut().take();
                let Ok(outcome) = outcome else { return };
                *in_flight.borrow_mut() = false;
                if *mounted.borrow() {
                    match outcome {
                        Ok(message) => status.set(WorkerCheck::Available(message)),
                        Err(error) => status.set(WorkerCheck::Failed(describe_error(error))),
                    }
                }
            });
        })
    };
    let (message, failed) = match &*status {
        WorkerCheck::NotChecked => ("Not checked".to_owned(), false),
        WorkerCheck::Checking => ("Checking…".to_owned(), false),
        WorkerCheck::Available(value) => (format!("Worker reachable: {value}"), false),
        WorkerCheck::Failed(value) => (format!("Worker unavailable: {value}"), true),
    };
    html! {
        <details data-learning-technical="" class="rounded-xl border border-line bg-surface p-4">
            <summary class="cursor-pointer font-semibold focus-visible:outline-2 focus-visible:outline-accent">{"Technical diagnostics"}</summary>
            <p class="mt-3 text-sm text-muted">{"Worker availability is diagnostic only. It does not start assessment or enable recording."}</p>
            <div class="mt-3 flex flex-wrap items-center gap-3">
                <button type="button" data-learning-worker-check="" onclick={on_check} disabled={matches!(&*status, WorkerCheck::Checking)} class="inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-3 text-sm font-semibold hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50">
                    <Icon data={IconData::LUCIDE_ACTIVITY} width="16px" />{"Check worker"}
                </button>
                <div data-learning-worker-status="" class="min-w-0 flex-1"><StatusNotice kind={if failed { StatusKind::Error } else { StatusKind::Information }} message={message}/></div>
            </div>
        </details>
    }
}
