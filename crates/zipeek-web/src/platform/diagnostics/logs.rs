use crate::platform::service_hooks::use_diagnostic_logs;
use gloo::timers::future::TimeoutFuture;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use zipeek_plugin_web::presentation::TechnicalDetails;
use zipeek_services::diagnostic_logs::LogSnapshot;
use zipeek_ui::{input::*, layout::*};

const FIELD: &str = "min-h-9 rounded-lg border border-line bg-surface px-3 text-sm text-ink";

#[function_component(ApplicationLogs)]
pub fn application_logs() -> Html {
    let service = use_diagnostic_logs();
    let snapshot = use_state_eq(|| None::<LogSnapshot>);
    let error = use_state_eq(|| None::<String>);
    let search = use_state_eq(String::new);
    let severity = use_state_eq(String::new);
    {
        let snapshot = snapshot.clone();
        let error = error.clone();
        use_effect_with((), move |_| {
            let cancelled = Rc::new(Cell::new(false));
            let active = cancelled.clone();
            spawn_local(async move {
                while !active.get() {
                    let result = service.snapshot().await;
                    if active.get() { break; }
                    match result {
                        Ok(value) => { snapshot.set(Some(value)); error.set(None); }
                        Err(failure) => error.set(Some(failure.to_string())),
                    }
                    TimeoutFuture::new(3000).await;
                }
            });
            move || cancelled.set(true)
        });
    }
    let on_search = { let search = search.clone(); Callback::from(move |event: InputEvent| search.set(event.target_unchecked_into::<HtmlInputElement>().value())) };
    let on_severity = { let severity = severity.clone(); Callback::from(move |value: AttrValue| severity.set(value.to_string())) };
    let needle = search.trim().to_lowercase();
    html! {
        <section
            class={PanelStyle::Standard.class()}
            aria-label="Application logs"
        >
            <h3 class="font-semibold">{"Application logs"}</h3>
            <p class="text-xs text-muted">
                {"Latest desktop log · Refreshes every 3 seconds while this view is open · Up to 200 recent records"}
            </p>
            <div class="flex flex-wrap gap-2">
                <TextField
                    class={FIELD}
                    label="Search application logs"
                    placeholder="Search event, component or target"
                    value={(*search).clone()}
                    on_input={on_search}
                />
                <SelectField
                    class={FIELD}
                    label="Severity"
                    value={(*severity).clone()}
                    on_change={on_severity}
                    options={[("", "All levels"), ("ERROR", "Error"), ("WARN", "Warning"), ("INFO", "Info"), ("DEBUG", "Debug"), ("TRACE", "Trace")].into_iter().map(|(value, label)| SelectOption::new(value, label)).collect::<Vec<_>>()}
                />
            </div>
            if let Some(error) = &*error {
                <p
                    role="alert"
                    class="break-words text-sm text-danger"
                >
                    {format!("Could not refresh application logs: {error}")}
                </p>
            }
            if let Some(data) = &*snapshot {
                <p
                    class="break-all text-xs text-muted"
                    title={data.directory.clone()}
                >
                    {format!("{} / {}", data.directory, data.filename.as_deref().unwrap_or("app.log"))}
                </p>
                if let Some(notice) = &data.notice { <p class="text-sm text-muted">{notice}</p> }
                if data.truncated { <p class="text-xs text-muted">{"Showing only the recent tail. Full history is in the log directory."}</p> }
                <div class="space-y-2">
                    {for data.records.iter().filter(|record| {
                        (severity.is_empty() || record.level == *severity) && (needle.is_empty() || [&record.message, &record.target, &record.fields].iter().any(|value| value.to_lowercase().contains(&needle)))
                    }).map(|record| html! {
                        <DisclosurePanel
                            class="rounded-lg border border-line p-3"
                            summary_class="cursor-theme-pointer"
                            summary={html! {
                                <div class="space-y-1">
                                    <div class="flex flex-wrap items-center gap-2">
                                        <span
                                            class={if record.level == "ERROR" { "text-danger font-medium" } else if record.level == "WARN" { "text-warning font-medium" } else { "text-muted" }}
                                        >
                                            {&record.level}
                                        </span>
                                        <span class="text-xs text-muted">
                                            {&record.timestamp}
                                        </span>
                                    </div>
                                    <p class="break-words text-sm">
                                        {&record.message}
                                    </p>
                                    <p class="break-all text-xs text-muted">
                                        {&record.target}
                                    </p>
                                </div>
                            }}
                        >
                            <TechnicalDetails
                                code="APP_LOG"
                                details={format!("{} {} {}\n{}\n{}", record.timestamp, record.level, record.target, record.message, record.fields)}
                            />
                        </DisclosurePanel>
                    })}
                </div>
            } else if error.is_none() {
                <p
                    role="status"
                    class="text-sm text-muted"
                >
                    {"Loading application logs…"}
                </p>
            }
        </section>
    }
}
