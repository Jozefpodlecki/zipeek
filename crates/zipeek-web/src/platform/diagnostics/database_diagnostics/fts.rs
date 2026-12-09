use zipeek_ui::typography::Typography;
use zipeek_ui::layout::DisclosurePanel;
use zipeek_ui::button::Button;
use crate::{platform::service_hooks::use_database_service, shared::ui::InlineError};
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::database::DatabaseService;

#[derive(Clone, Deserialize, PartialEq)]
struct Extension {
    installed: bool,
    loaded: bool,
    install_path: Option<String>,
    extension_version: Option<String>,
}

#[derive(Clone, Deserialize, PartialEq)]
struct Setting {
    name: String,
    value: String,
}

#[derive(Clone, Deserialize, PartialEq)]
struct Freshness {
    dirty: u64,
}

#[derive(Clone, PartialEq)]
struct Snapshot {
    extension: Extension,
    settings: Vec<Setting>,
    dirty: u64,
}

async fn snapshot(database: &DatabaseService) -> Result<Snapshot, String> {
    let extensions: Vec<Extension> = database.query("SELECT installed, loaded, install_path, extension_version FROM duckdb_extensions() WHERE extension_name = 'fts'", vec![]).await.map_err(|error| error.to_string())?;
    let extension = extensions
        .into_iter()
        .next()
        .ok_or("FTS extension not reported")?;
    let settings: Vec<Setting> = database.query("SELECT name, value FROM duckdb_settings() WHERE name IN ('enable_external_access','autoload_known_extensions','autoinstall_known_extensions','extension_directory','lock_configuration') ORDER BY name", vec![]).await.map_err(|error| error.to_string())?;
    let rows: Vec<Freshness> = database
        .query(
            "SELECT count(*) AS dirty FROM lexical_search_updates",
            vec![],
        )
        .await
        .map_err(|error| error.to_string())?;
    let dirty = rows.first().ok_or("Missing FTS freshness result")?.dirty;
    Ok(Snapshot {
        extension,
        settings,
        dirty,
    })
}

#[function_component(FtsDiagnostics)]
pub fn fts_diagnostics() -> Html {
    let database = use_database_service();
    let result = use_state(|| None::<Result<Snapshot, String>>);
    let busy = use_state_eq(|| false);
    let confirm = use_state_eq(|| false);
    let action_error = use_state(|| None::<String>);
    let rebuilding = use_state_eq(|| false);
    let rebuilt = use_state_eq(|| false);
    let refresh = {
        let database = database.clone();
        let result = result.clone();
        let busy = busy.clone();
        Callback::from(move |_: MouseEvent| {
            if *busy {
                return;
            }
            let database = database.clone();
            let result = result.clone();
            let busy = busy.clone();
            busy.set(true);
            spawn_local(async move {
                result.set(Some(snapshot(&database).await));
                busy.set(false);
            });
        })
    };
    {
        let database = database.clone();
        let result = result.clone();
        let busy = busy.clone();
        use_effect_with(database.clone(), move |_| {
            busy.set(true);
            spawn_local(async move {
                result.set(Some(snapshot(&database).await));
                busy.set(false);
            });
        });
    }
    let rebuild = {
        let database = database.clone();
        let result = result.clone();
        let busy = busy.clone();
        let confirm = confirm.clone();
        let action_error = action_error.clone();
        let rebuilding = rebuilding.clone();
        let rebuilt = rebuilt.clone();
        Callback::from(move |_: MouseEvent| {
            if *busy {
                return;
            }
            if !*confirm {
                confirm.set(true);
                return;
            }
            confirm.set(false);
            busy.set(true);
            rebuilding.set(true);
            rebuilt.set(false);
            action_error.set(None);
            let database = database.clone();
            let result = result.clone();
            let busy = busy.clone();
            let action_error = action_error.clone();
            let rebuilding = rebuilding.clone();
            let rebuilt = rebuilt.clone();
            spawn_local(async move {
                match database.rebuild_fts().await {
                    Ok(()) => rebuilt.set(true),
                    Err(error) => action_error.set(Some(error.to_string())),
                }
                result.set(Some(snapshot(&database).await));
                rebuilding.set(false);
                busy.set(false);
            });
        })
    };
    html! {
        <section class="mt-4 min-w-0 space-y-3 rounded-xl border border-line bg-surface p-3" data-component="fts-diagnostics">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h4 class="flex items-center gap-2 font-semibold"><Icon data={IconData::LUCIDE_SEARCH} width="18" height="18" />{"Full-text search"}</h4>
                <Button class="inline-flex items-center gap-2 rounded-lg border border-line px-3 py-2 text-sm hover:bg-raised disabled:opacity-50" on_click={refresh.clone()} disabled={*busy}><Icon data={IconData::LUCIDE_REFRESH_CW} width="16" height="16" />{"Refresh"}</Button>
            </div>
            if *busy { <p role="status" class={Typography::BodyMuted.class()}>{if *rebuilding { "Rebuilding search index…" } else { "Checking search index…" }}</p> }
            if let Some(Err(error)) = &*result { <InlineError message="Search diagnostics unavailable" code="FTS_DIAGNOSTICS" details={error.clone()} on_retry={Some(refresh)} /> }
            if let Some(Ok(data)) = &*result {
                <dl class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] gap-2 text-sm">
                    <dt class="text-muted">{"Extension installed"}</dt><dd>{if data.extension.installed { "Yes" } else { "No / explicitly loaded" }}</dd>
                    <dt class="text-muted">{"Extension loaded"}</dt><dd class={if data.extension.loaded { "text-success" } else { "text-danger" }}>{if data.extension.loaded { "Yes" } else { "No" }}</dd>
                    <dt class="text-muted">{"Extension version"}</dt><dd>{data.extension.extension_version.as_deref().unwrap_or("Unknown")}</dd>
                    <dt class="text-muted">{"Updated entries using fallback search"}</dt><dd class="tabular-nums">{data.dirty}</dd>
                    <dt class="text-muted">{"Index freshness"}</dt><dd class={if data.dirty == 0 { "text-success" } else { "text-warning" }}>{if data.dirty == 0 { "Current" } else { "Rebuild recommended" }}</dd>
                </dl>
                <DisclosurePanel class="text-xs text-muted" summary_class="cursor-theme-pointer" summary={html! {{"Extension and security settings"}}}>
                    <p class="break-all py-2">{data.extension.install_path.as_deref().unwrap_or("No installation path reported")}</p>
                    <dl class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] gap-2">
                        {for data.settings.iter().map(|setting| html! { <><dt class="break-all">{&setting.name}</dt><dd class="break-all">{&setting.value}</dd></> })}
                    </dl>
                </DisclosurePanel>
                <p class={Typography::Caption.class()}>{"Rebuilding updates the BM25 index from current dictionary documents. It is serialized with other dictionary operations and may temporarily delay searches. No lexical entries are deleted."}</p>
                <Button class="inline-flex items-center gap-2 rounded-lg border border-line px-3 py-2 text-sm hover:bg-raised disabled:opacity-50" on_click={rebuild} disabled={*busy || !data.extension.loaded}>
                    <Icon data={IconData::LUCIDE_DATABASE} width="16" height="16" />{if *confirm { "Confirm rebuild" } else { "Rebuild index" }}
                </Button>
                if *confirm { <Button class="ml-2 text-sm text-muted" on_click={Callback::from(move |_| confirm.set(false))}>{"Cancel"}</Button> }
            }
            if *rebuilt && !*busy { <p role="status" class="flex items-center gap-2 text-sm text-success"><Icon data={IconData::LUCIDE_CHECK_CIRCLE} width="16" height="16" />{"Search index rebuilt"}</p> }
            if let Some(error) = &*action_error { <InlineError message="Could not rebuild search index" code="FTS_REBUILD" details={error.clone()} /> }
        </section>
    }
}
