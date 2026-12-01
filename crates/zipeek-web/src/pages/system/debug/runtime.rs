use js_sys::{Function, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::hooks::use_app_environment;

#[derive(Clone, PartialEq)]
struct RuntimeSnapshot {
    user_agent: String,
    language: String,
    online: bool,
    local_storage_bytes: Option<usize>,
    origin_used: Option<f64>,
    origin_quota: Option<f64>,
    persisted: Option<bool>,
}

fn property(object: &JsValue, name: &str) -> Option<JsValue> {
    Reflect::get(object, &JsValue::from_str(name)).ok()
}

async fn call_storage(storage: &JsValue, name: &str) -> Option<JsValue> {
    let method: Function = property(storage, name)?.dyn_into().ok()?;
    let result = method.call0(storage).ok()?;
    JsFuture::from(Promise::resolve(&result)).await.ok()
}

fn local_storage_bytes(storage: &web_sys::Storage) -> Option<usize> {
    let mut total = 0usize;
    for index in 0..storage.length().ok()? {
        let key = storage.key(index).ok()??;
        let value = storage.get_item(&key).ok()??;
        total = total.saturating_add((key.encode_utf16().count() + value.encode_utf16().count()) * 2);
    }
    Some(total)
}

async fn collect(navigator: web_sys::Navigator, storage: web_sys::Storage) -> RuntimeSnapshot {
    let manager = property(navigator.as_ref(), "storage");
    let estimate = if let Some(ref manager) = manager {
        call_storage(manager, "estimate").await
    } else {
        None
    };
    let persisted = if let Some(ref manager) = manager {
        call_storage(manager, "persisted").await.and_then(|value| value.as_bool())
    } else {
        None
    };
    RuntimeSnapshot {
        user_agent: navigator.user_agent().unwrap_or_else(|_| "Unavailable".into()),
        language: property(navigator.as_ref(), "language").and_then(|value| value.as_string()).unwrap_or_default(),
        online: property(navigator.as_ref(), "onLine").and_then(|value| value.as_bool()).unwrap_or(false),
        local_storage_bytes: local_storage_bytes(&storage),
        origin_used: estimate.as_ref().and_then(|value| property(value, "usage")).and_then(|value| value.as_f64()),
        origin_quota: estimate.as_ref().and_then(|value| property(value, "quota")).and_then(|value| value.as_f64()),
        persisted,
    }
}

fn format_size(bytes: f64) -> String {
    if bytes >= 1_048_576.0 {
        format!("{:.1} MiB", bytes / 1_048_576.0)
    } else {
        format!("{:.1} KiB", bytes / 1024.0)
    }
}

#[function_component(RuntimeDiagnostics)]
pub(super) fn runtime_diagnostics() -> Html {
    let environment = use_app_environment();
    let snapshot = use_state(|| None::<RuntimeSnapshot>);
    let refresh = use_state(|| 0u64);
    {
        let snapshot = snapshot.clone();
        let navigator = environment.navigator.clone();
        let storage = environment.local_storage.clone();
        use_effect_with(*refresh, move |_| {
            let active = std::rc::Rc::new(std::cell::Cell::new(true));
            let pending = active.clone();
            spawn_local(async move {
                let result = collect(navigator, storage).await;
                if pending.get() {
                    snapshot.set(Some(result));
                }
            });
            move || active.set(false)
        });
    }
    let on_refresh = {
        let refresh = refresh.clone();
        Callback::from(move |_: MouseEvent| refresh.set(refresh.saturating_add(1)))
    };
    html! {
        <section class="space-y-3 border-t border-line pt-4" aria-label="Runtime and storage diagnostics">
            <div class="flex items-center justify-between gap-3">
                <h3 class="flex items-center gap-2 font-semibold"><Icon data={IconData::LUCIDE_MONITOR} width="17" height="17" />{"Runtime & storage"}</h3>
                <button type="button" onclick={on_refresh} class="rounded-lg border border-line px-3 py-1.5 text-xs hover:bg-raised">{"Refresh"}</button>
            </div>
            {if let Some(data) = &*snapshot {
                html! {
                    <dl class="grid grid-cols-[minmax(8rem,1fr)_2fr] gap-3 text-sm">
                        <dt>{"WebView / user agent"}</dt><dd class="break-all text-muted">{&data.user_agent}</dd>
                        <dt>{"Browser language"}</dt><dd>{&data.language}</dd>
                        <dt>{"Online"}</dt><dd>{if data.online { "Yes" } else { "No" }}</dd>
                        <dt>{"Origin storage used (estimate)"}</dt><dd>{data.origin_used.map(format_size).unwrap_or_else(|| "Unavailable".into())}</dd>
                        <dt>{"Origin quota (estimate)"}</dt><dd>{data.origin_quota.map(format_size).unwrap_or_else(|| "Unavailable".into())}</dd>
                        <dt>{"Origin quota remaining (estimate)"}</dt><dd>{match (data.origin_quota, data.origin_used) { (Some(quota), Some(used)) => format_size((quota - used).max(0.0)), _ => "Unavailable".into() }}</dd>
                        <dt>{"Persistent storage"}</dt><dd>{match data.persisted { Some(true) => "Yes", Some(false) => "No", None => "Unavailable" }}</dd>
                        <dt>{"localStorage (approximate)"}</dt><dd>{data.local_storage_bytes.map(|bytes| format_size(bytes as f64)).unwrap_or_else(|| "Unavailable".into())}</dd>
                    </dl>
                }
            } else {
                html! { <p role="status" class="text-sm text-muted">{"Loading runtime diagnostics"}</p> }
            }}
            <p class="text-xs text-muted">{"Origin quota and usage are browser estimates, not physical disk free space. localStorage is an approximate UTF-16 payload size and may be included in origin usage."}</p>
        </section>
    }
}
