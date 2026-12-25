use crate::platform::browser::use_browser_document;
#[cfg(debug_assertions)]
use crate::platform::service_hooks::use_is_desktop;
use crate::platform::service_hooks::use_native_storage;
use zipeek_plugin_web::presentation::InlineError;
use wasm_bindgen_futures::spawn_local;
use zipeek_ui::typography::Typography;

#[cfg(debug_assertions)]
mod fts;
mod simulator;
mod state;

use simulator::PersistenceSimulator;

use zipeek_db::wasm::PersonalDbProbe;
use zipeek_db::wasm::ProbeReport;

use std::{cell::Cell, rc::Rc};
use yew::prelude::*;

use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::hooks::use_database_status;
use crate::platform::diagnostics::StorageStatistics;
use crate::platform::diagnostics::use_database_debug_service;

#[derive(Clone, Default, PartialEq)]
struct DictionaryMetadata {
    statistics: Option<Result<StorageStatistics, String>>,
    storage_tags: Option<Result<String, String>>,
}

#[function_component(DatabaseDiagnostics)]
pub fn database_diagnostics() -> Html {
    let debug_queries = use_database_debug_service();
    let cap_document = use_browser_document();
    #[cfg(debug_assertions)]
    let cap_is_desktop = use_is_desktop();
    let native_storage = use_native_storage();
    let probe = use_state(|| None::<Result<ProbeReport, String>>);
    let metadata = use_state(DictionaryMetadata::default);
    {
        let probe = probe.clone();
        let document = cap_document.clone();
        use_effect_with((), move |_| {
            let active = Rc::new(Cell::new(true));
            if !native_storage {
                let pending = active.clone();
                spawn_local(async move {
                    let result = PersonalDbProbe::run(&document)
                        .await
                        .map_err(|error| error.to_string());
                    if pending.get() {
                        probe.set(Some(result));
                    }
                });
            }
            move || active.set(false)
        });
    }
    let status = use_database_status();

    {
        let metadata = metadata.clone();
        use_effect_with(status.clone(), move |status| {
            let active = Rc::new(Cell::new(true));
            let pending = active.clone();
            match status {
                DatabaseStatus::Loading => {
                    metadata.set(DictionaryMetadata::default());
                }
                DatabaseStatus::Failed(message) => {
                    metadata.set(DictionaryMetadata {
                        statistics: Some(Err(format!("Dictionary unavailable: {message}"))),
                        storage_tags: None,
                    });
                }
                DatabaseStatus::Ready(_) => {
                    metadata.set(DictionaryMetadata::default());
                    spawn_local(async move {
                        let (result, tags) = (
                            debug_queries
                                .storage_statistics()
                                .await
                                .map_err(|error| error.to_string()),
                            debug_queries
                                .actual_storage_tags()
                                .await
                                .map_err(|error| error.to_string()),
                        );
                        if pending.get() {
                            metadata.set(DictionaryMetadata {
                                statistics: Some(result),
                                storage_tags: Some(tags),
                            });
                        }
                    });
                }
            }
            move || active.set(false)
        });
    }

    let manifest_details = match &status {
        DatabaseStatus::Ready(info) => html! {
            <dl class="mt-3 grid grid-cols-2 gap-2 text-sm">
                <dt class="text-muted">{"DuckDB"}</dt>
                <dd>{&info.engine}</dd>
                if !native_storage {
                    <dt class="text-muted">{"Generator"}</dt>
                    <dd>{&info.native_engine}</dd>
                }
                <dt class="text-muted">{"Storage format"}</dt>
                <dd>{match &metadata.storage_tags {
                    Some(Ok(tags)) => extract_storage_version(tags).unwrap_or("Unknown"),
                    Some(Err(_)) => "Unavailable",
                    None => "Loading...",
                }}</dd>
                if !native_storage {
                    <dt class="text-muted">{"Storage compatibility"}</dt>
                    <dd role="status">{match &*probe {
                        None => "Checking…",
                        Some(Ok(report)) => extract_storage_version(&report.storage_tags).unwrap_or("Unknown"),
                        Some(Err(_)) => "Check failed",
                    }}</dd>
                }
                <dt class="text-muted">{"Words"}</dt>
                <dd>{info.row_count}</dd>
            </dl>
        },
        _ => Html::default(),
    };

    let storage_details = match &metadata.statistics {
        None => html! { <p role="status">{"Reading database metadata..."}</p> },
        Some(Err(error)) => html! {
            <InlineError
                message="DuckDB storage metadata unavailable"
                code="DUCKDB_STATISTICS"
                details={error.clone()}
            />
        },
        Some(Ok(info)) => html! {
            <dl
                data-duckdb-statistics=""
                class="mt-3 grid grid-cols-2 gap-2 text-sm"
            >
                <dt class="text-muted">{"Size"}</dt><dd>{&info.database_size}</dd>
                <dt class="text-muted">{"Block size (bytes)"}</dt><dd>{&info.block_size}</dd>
                <dt class="text-muted">{"Total blocks"}</dt><dd>{&info.total_blocks}</dd>
                <dt class="text-muted">{"Used blocks"}</dt><dd>{&info.used_blocks}</dd>
                <dt class="text-muted">{"Free blocks"}</dt><dd>{&info.free_blocks}</dd>
                <dt class="text-muted">{"WAL"}</dt><dd>{&info.wal_size}</dd>
            </dl>
        },
    };

    #[cfg(debug_assertions)]
    let fts_diagnostics = match &status {
        DatabaseStatus::Ready(info) if cap_is_desktop => match &info.native_fts {
            Some(extension) => html! { <fts::FtsDiagnostics extension={extension.clone()} /> },
            None => {
                html! {
                    <InlineError
                        message="Search diagnostics unavailable"
                        code="FTS_DIAGNOSTICS"
                        details={"Native FTS metadata missing from database initialization".to_owned()}
                    />
                }
            }
        },
        _ => Html::default(),
    };
    #[cfg(not(debug_assertions))]
    let fts_diagnostics = Html::default();

    html! {
        <section
            class="rounded-xl border border-line bg-raised p-4"
            data-duckdb-diagnostics=""
        >
            <h3 class={Typography::Heading.class()}>{"Dictionary"}</h3>
            {manifest_details}
            {storage_details}
            {if let Some(Err(error)) = &metadata.storage_tags { html! {
                <InlineError
                    message="Storage format unavailable"
                    code="DUCKDB_STORAGE_FORMAT"
                    details={error.clone()}
                />
            }} else { Html::default() }}
            {if let Some(Err(error)) = &*probe { html! {
                <InlineError
                    message="Storage compatibility check failed"
                    code="DUCKDB_COMPATIBILITY"
                    details={error.clone()}
                />
            }} else { Html::default() }}
            {fts_diagnostics}
            if !native_storage { <PersistenceSimulator /> }
        </section>
    }
}

fn extract_storage_version(tags: &str) -> Option<&str> {
    let index = tags.find("storage_version")?;
    let tail = &tags[index + "storage_version".len()..];
    let start = tail.find('v')?;
    let version = &tail[start..];
    let len = version
        .bytes()
        .take_while(|byte| byte.is_ascii_digit() || *byte == b'v' || *byte == b'.' || *byte == b'+')
        .count();
    (len > 1).then_some(&version[..len])
}
