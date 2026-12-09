use zipeek_ui::typography::Typography;
use crate::platform::browser::use_browser_document;
use crate::platform::service_hooks::use_is_desktop;
use wasm_bindgen_futures::spawn_local;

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
    let cap_is_desktop = use_is_desktop();
    let probe = use_state(|| None::<Result<ProbeReport, String>>);
    let metadata = use_state(DictionaryMetadata::default);
    {
        let probe = probe.clone();
        let document = cap_document.clone();
        let is_desktop = cap_is_desktop;
        use_effect_with((), move |_| {
            let active = Rc::new(Cell::new(true));
            if !is_desktop {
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
                <dt>{if cap_is_desktop { "Native DuckDB engine" } else { "Browser DuckDB engine" }}</dt>
                <dd>{&info.engine}</dd>
                <dt>{"Generator DuckDB engine"}</dt>
                <dd>{&info.native_engine}</dd>
                <dt>{"Dictionary storage version"}</dt>
                <dd>{match &metadata.storage_tags {
                    Some(Ok(tags)) => extract_storage_version(tags).unwrap_or("Unknown"),
                    Some(Err(_)) => "Unavailable",
                    None => "Loading...",
                }}</dd>
                <dt>{if cap_is_desktop { "Native storage version" } else { "WASM supported storage version" }}</dt>
                <dd role="status">{if cap_is_desktop {
                    info.storage_compatibility.as_str()
                } else {
                    match &*probe {
                        None => "Checking...",
                        Some(Ok(report)) => extract_storage_version(&report.storage_tags).unwrap_or("Unknown"),
                        Some(Err(_)) => "Check failed",
                    }
                }}</dd>
                <dt>{"Dictionary words"}</dt>
                <dd>{info.row_count}</dd>
            </dl>
        },
        _ => Html::default(),
    };

    let storage_details = match &metadata.statistics {
        None => html! { <p role="status">{"Reading database metadata..."}</p> },
        Some(Err(error)) => html! {
            <p role="status" class="break-all">
                {format!("DuckDB storage metadata unavailable: {error}")}
            </p>
        },
        Some(Ok(info)) => html! {
            <dl data-duckdb-statistics="" class="mt-3 grid grid-cols-2 gap-2 text-sm">
                <dt>{"Database size"}</dt><dd>{&info.database_size}</dd>
                <dt>{"Block size (bytes)"}</dt><dd>{&info.block_size}</dd>
                <dt>{"Total blocks"}</dt><dd>{&info.total_blocks}</dd>
                <dt>{"Used blocks"}</dt><dd>{&info.used_blocks}</dd>
                <dt>{"Free blocks"}</dt><dd>{&info.free_blocks}</dd>
                <dt>{"WAL size"}</dt><dd>{&info.wal_size}</dd>
            </dl>
        },
    };

    #[cfg(debug_assertions)]
    let fts_diagnostics = if cap_is_desktop {
        html! { <fts::FtsDiagnostics /> }
    } else {
        Html::default()
    };
    #[cfg(not(debug_assertions))]
    let fts_diagnostics = Html::default();

    html! {
        <section class="rounded-xl border border-line bg-raised p-4" data-duckdb-diagnostics="">
            <h3 class={Typography::Heading.class()}>{"Loaded dictionary storage"}</h3>
            <p class="mt-1 text-xs text-muted">
                {if cap_is_desktop { "Live native DuckDB metadata from the desktop dictionary." } else { "Live storage metadata from the loaded dictionary and the browser DuckDB runtime." }}
            </p>
            {manifest_details}
            {storage_details}
            {if let Some(Err(error)) = &metadata.storage_tags { html! {
                <p role="alert" class="mt-2 break-words text-sm text-danger">{format!("Unable to query actual dictionary storage version: {error}")}</p>
            }} else { Html::default() }}
            {if let Some(Err(error)) = &*probe { html! {
                <p role="alert" class="mt-2 break-words text-sm text-danger">{format!("WASM storage check failed: {error}")}</p>
            }} else { Html::default() }}
            {fts_diagnostics}
            <PersistenceSimulator disabled={cap_is_desktop} />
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
