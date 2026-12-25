use super::runtime_identity::RuntimeIdentity;
use crate::platform::browser::use_browser_navigator;
use crate::platform::service_hooks::use_is_desktop;
use crate::platform::storage::use_local_storage;
use crate::shared::ui::Drawer;
use js_sys::{Function, Promise, Reflect};
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Navigator, Storage};
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::progress::LinearProgress;
use zipeek_ui::typography::Typography;

#[derive(Clone, PartialEq)]
struct RuntimeSnapshot {
    identity: RuntimeIdentity,
    user_agent: String,
    language: String,
    platform: String,
    online: Option<bool>,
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

fn local_storage_bytes(storage: &Storage) -> Option<usize> {
    let mut total = 0usize;
    for index in 0..storage.length().ok()? {
        let key = storage.key(index).ok()??;
        let value = storage.get_item(&key).ok()??;
        total =
            total.saturating_add((key.encode_utf16().count() + value.encode_utf16().count()) * 2);
    }
    Some(total)
}

async fn collect(navigator: Navigator, storage: Storage, desktop: bool) -> RuntimeSnapshot {
    let user_agent = navigator.user_agent().unwrap_or_default();
    let identity = RuntimeIdentity::collect(&navigator, &user_agent, desktop).await;
    let manager = property(navigator.as_ref(), "storage");
    let estimate = if let Some(ref manager) = manager {
        call_storage(manager, "estimate").await
    } else {
        None
    };
    let persisted = if let Some(ref manager) = manager {
        call_storage(manager, "persisted")
            .await
            .and_then(|value| value.as_bool())
    } else {
        None
    };
    RuntimeSnapshot {
        identity,
        user_agent,
        platform: property(navigator.as_ref(), "platform")
            .and_then(|value| value.as_string())
            .unwrap_or_else(|| "Unavailable".into()),
        language: property(navigator.as_ref(), "language")
            .and_then(|value| value.as_string())
            .unwrap_or_default(),
        online: property(navigator.as_ref(), "onLine").and_then(|value| value.as_bool()),
        local_storage_bytes: local_storage_bytes(&storage),
        origin_used: estimate
            .as_ref()
            .and_then(|value| property(value, "usage"))
            .and_then(|value| value.as_f64()),
        origin_quota: estimate
            .as_ref()
            .and_then(|value| property(value, "quota"))
            .and_then(|value| value.as_f64()),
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

#[derive(Properties, PartialEq)]
pub struct RuntimeDiagnosticsProps {
    #[prop_or_default]
    pub storage: bool,
}

#[function_component(RuntimeDiagnostics)]
pub fn runtime_diagnostics(props: &RuntimeDiagnosticsProps) -> Html {
    let cap_local_storage = use_local_storage();
    let desktop = use_is_desktop();
    let raw_open = use_state(|| false);
    let cap_navigator = use_browser_navigator();
    let snapshot = use_state(|| None::<RuntimeSnapshot>);
    let refresh = use_state(|| 0u64);
    {
        let snapshot = snapshot.clone();
        let navigator = cap_navigator.clone();
        let storage = cap_local_storage.clone();
        use_effect_with(*refresh, move |_| {
            snapshot.set(None);
            let active = Rc::new(Cell::new(true));
            let pending = active.clone();
            spawn_local(async move {
                let result = collect(navigator, storage, desktop).await;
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
    let loading = snapshot.is_none();
    let open_raw = {
        let raw_open = raw_open.clone();
        Callback::from(move |_: MouseEvent| raw_open.set(true))
    };
    let close_raw = {
        let raw_open = raw_open.clone();
        Callback::from(move |_: ()| raw_open.set(false))
    };
    html! {
        <section
            class="space-y-2 border-t border-line pt-3"
            aria-label={if props.storage { "Storage diagnostics" } else { "Runtime diagnostics" }}
            data-runtime-diagnostics=""
        >
            <div class="flex items-center justify-between gap-3">
                <h3 class={Typography::Heading.class()}>
                    {if props.storage { "WebView storage" } else { "Runtime environment" }}
                </h3>
                <IconButton
                    on_click={on_refresh}
                    disabled={loading}
                    title="Refresh diagnostics"
                    label="Refresh diagnostics"
                    class="inline-flex size-10 items-center justify-center rounded-md hover:bg-raised disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-accent"
                    data={DataAttributes::default().with("data-runtime-refresh", "")}
                    icon={IconData::LUCIDE_REFRESH_CW}
                    width="18"
                    height="18"
                    icon_class={if loading { "animate-spin motion-reduce:animate-none" } else { "" }}
                />
            </div>
            if let Some(data) = &*snapshot {
                if props.storage {
                    if let (Some(used), Some(quota)) = (data.origin_used, data.origin_quota) {
                        if quota.is_finite() && quota > 0.0 && used.is_finite() && used >= 0.0 {
                            <div class="space-y-2">
                                <div class="flex flex-wrap items-baseline justify-between gap-2">
                                    <strong class="text-xl">
                                        {format_size(used)}
                                    </strong>
                                    <span class={Typography::BodyMuted.class()}>
                                        {format!("{} estimated quota", format_size(quota))}
                                    </span>
                                </div>
                                <LinearProgress
                                    class="h-2 rounded-full bg-surface overflow-hidden"
                                    label="Estimated origin storage usage"
                                    maximum="100"
                                    value={format!("{:.1}", (used / quota * 100.0).clamp(0.0,100.0))}
                                >
                                    <div
                                        class="h-full rounded-full bg-accent"
                                        style={format!("width:{}%", (used / quota * 100.0).clamp(0.0,100.0))}
                                    />
                                </LinearProgress>
                            </div>
                        }
                    }
                    <dl class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] gap-x-4 gap-y-1 text-sm">
                        <dt class="text-muted">
                            {"Origin storage used (estimate)"}
                        </dt>
                        <dd>
                            {data.origin_used.map(format_size).unwrap_or_else(|| "Unavailable".into())}
                        </dd>
                        <dt class="text-muted">
                            {"Origin quota (estimate)"}
                        </dt>
                        <dd>
                            {data.origin_quota.map(format_size).unwrap_or_else(|| "Unavailable".into())}
                        </dd>
                        <dt class="text-muted">
                            {"Origin quota remaining (estimate)"}
                        </dt>
                        <dd>
                            {match (data.origin_quota, data.origin_used) { (Some(quota), Some(used)) => format_size((quota - used).max(0.0)), _ => "Unavailable".into() }}
                        </dd>
                        <dt class="text-muted">
                            {"Persistent storage"}
                        </dt>
                        <dd>
                            {match data.persisted { Some(true) => "Granted", Some(false) => "Not granted", None => "Unavailable" }}
                        </dd>
                        <dt class="text-muted">
                            {"localStorage readable"}
                        </dt>
                        <dd>
                            {if data.local_storage_bytes.is_some() { "Yes" } else { "Unavailable" }}
                        </dd>
                        <dt class="text-muted">
                            {"localStorage (approximate)"}
                        </dt>
                        <dd>
                            {data.local_storage_bytes.map(|bytes| format_size(bytes as f64)).unwrap_or_else(|| "Unavailable".into())}
                        </dd>
                    </dl>
                    <p class={Typography::Caption.class()}>
                        {"Origin quota and usage are browser estimates, not physical disk free space. localStorage is an approximate UTF-16 payload size and may be included in origin usage."}
                    </p>
                } else {
                    <dl class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] gap-x-4 gap-y-1 text-sm">
                        <dt class="text-muted">
                            {"Host"}
                        </dt>
                        <dd>
                            {data.identity.host()}
                        </dd>
                        <dt class="text-muted">
                            {"Operating system"}
                        </dt>
                        <dd data-runtime-os="">
                            {data.identity.operating_system()}
                        </dd>
                        <dt class="text-muted">
                            {"Reported architecture"}
                        </dt>
                        <dd data-runtime-architecture="">
                            {data.identity.architecture()}
                        </dd>
                        <dt class="text-muted">
                            {"Browser identity"}
                        </dt>
                        <dd data-runtime-browser="">
                            {data.identity.browser()}
                        </dd>
                        <dt class="text-muted">
                            {"Locale"}
                        </dt>
                        <dd>
                            {if data.language.is_empty() { "Unavailable" } else { &data.language }}
                        </dd>
                        <dt class="text-muted">
                            {"Connectivity (browser report)"}
                        </dt>
                        <dd>
                            {match data.online { Some(true) => "Online", Some(false) => "Offline", None => "Unavailable" }}
                        </dd>
                    </dl>
                    <Button
                        on_click={open_raw}
                        class="text-sm text-muted underline focus-visible:outline-2 focus-visible:outline-accent"
                        data={DataAttributes::default().with("data-runtime-raw", "")}
                    >
                        {"Raw runtime information"}
                    </Button>
                    if *raw_open {
                        <Drawer
                            title="Raw runtime information"
                            on_close={close_raw}
                        >
                            <dl class="space-y-2 text-sm">
                                <dt class="font-medium">
                                    {"User agent"}
                                </dt>
                                <dd class="break-all text-muted">
                                    {if data.user_agent.is_empty() { "Unavailable" } else { &data.user_agent }}
                                </dd>
                                <dt class="font-medium">
                                    {"Legacy platform"}
                                </dt>
                                <dd class="text-muted">
                                    {&data.platform}
                                </dd>
                                <dt class="font-medium">
                                    {"Identity evidence"}
                                </dt>
                                <dd class="whitespace-pre-wrap break-words text-muted">
                                    {data.identity.raw_details()}
                                </dd>
                            </dl>
                        </Drawer>
                    }
                }
            } else {
                <p
                    role="status"
                    class={Typography::BodyMuted.class()}
                >
                    {"Loading diagnostics"}
                </p>
            }
        </section>
    }
}
