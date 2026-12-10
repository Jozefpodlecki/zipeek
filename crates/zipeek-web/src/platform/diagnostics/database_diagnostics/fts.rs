use zipeek_ui::typography::Typography;
use zipeek_ui::layout::DisclosurePanel;
use zipeek_ui::button::{Button, ButtonVariant, IconButton};
use zipeek_db::contracts::NativeFtsExtension;
use crate::{platform::service_hooks::use_database_service, shared::ui::InlineError};
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::database::DatabaseService;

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
    settings: Vec<Setting>,
    dirty: u64,
}

async fn snapshot(database: &DatabaseService) -> Result<Snapshot, String> {
    let settings: Vec<Setting> = database.query("SELECT 'enable_external_access' AS name, CAST(current_setting('enable_external_access') AS VARCHAR) AS value UNION ALL SELECT 'autoload_known_extensions', CAST(current_setting('autoload_known_extensions') AS VARCHAR) UNION ALL SELECT 'autoinstall_known_extensions', CAST(current_setting('autoinstall_known_extensions') AS VARCHAR) UNION ALL SELECT 'lock_configuration', CAST(current_setting('lock_configuration') AS VARCHAR)", vec![]).await.map_err(|error| error.to_string())?;
    let rows: Vec<Freshness> = database
        .query(
            "SELECT count(*) AS dirty FROM lexical_search_updates",
            vec![],
        )
        .await
        .map_err(|error| error.to_string())?;
    let dirty = rows.first().ok_or("Missing FTS freshness result")?.dirty;
    Ok(Snapshot {
        settings,
        dirty,
    })
}

#[derive(Properties, PartialEq)]
pub struct FtsDiagnosticsProps {
    pub extension: NativeFtsExtension,
}

#[function_component(FtsDiagnostics)]
pub fn fts_diagnostics(props: &FtsDiagnosticsProps) -> Html {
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
        use_effect_with((database.clone(), props.extension.clone()), move |_| {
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
        <section class="mt-5 min-w-0 space-y-3 border-t border-line pt-4" data-component="fts-diagnostics">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h4 class={Typography::Heading.class()}>{"Full-text search"}</h4>
                <IconButton variant={ButtonVariant::IconOutline} icon={IconData::LUCIDE_REFRESH_CW} label="Refresh search diagnostics" title="Refresh" on_click={refresh} disabled={*busy} class="disabled:opacity-50" icon_class={if *busy { "animate-spin motion-reduce:animate-none" } else { "" }} />
            </div>
            if *busy { <p role="status" class={Typography::BodyMuted.class()}>{if *rebuilding { "Rebuilding search index…" } else { "Checking search index…" }}</p> }
            if let Some(Err(error)) = &*result { <InlineError message="Search diagnostics unavailable" code="FTS_DIAGNOSTICS" details={error.clone()} /> }
            if let Some(Ok(data)) = &*result {
                <dl class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] gap-2 text-sm">
                    <dt class="text-muted">{"Extension"}</dt><dd class="text-success">{"Loaded"}</dd>
                    <dt class="text-muted">{"Index"}</dt><dd class={if data.dirty == 0 { "text-success" } else { "text-warning" }}>{if data.dirty == 0 { "Current" } else { "Rebuild recommended" }}</dd>
                    <dt class="text-muted">{"Pending updates"}</dt><dd class="tabular-nums">{data.dirty}</dd>
                </dl>
                <DisclosurePanel class="text-xs text-muted" summary_class="cursor-theme-pointer" summary={html! {{"Technical details"}}}>
                    <p class="break-all py-2">{&props.extension.path}</p>
                    <p class="pb-2">{format!("Extension version: {}", props.extension.version.as_deref().unwrap_or("Unknown"))}</p>
                    <dl class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] gap-2">
                        {for data.settings.iter().map(|setting| html! { <><dt class="break-all">{&setting.name}</dt><dd class="break-all">{&setting.value}</dd></> })}
                    </dl>
                </DisclosurePanel>
                <div class="flex flex-wrap items-center gap-2">
                    <Button variant={ButtonVariant::CompactSecondary} on_click={rebuild} disabled={*busy}>
                        {if *confirm { "Confirm rebuild" } else { "Rebuild index" }}
                    </Button>
                    if *confirm { <Button variant={ButtonVariant::CompactOutline} on_click={Callback::from(move |_| confirm.set(false))}>{"Cancel"}</Button> }
                </div>
                if *confirm { <p class={Typography::Caption.class()}>{"Searches may be delayed during rebuild. No lexical entries are deleted."}</p> }
            }
            if *rebuilt && !*busy { <p role="status" class="flex items-center gap-2 text-sm text-success"><Icon data={IconData::LUCIDE_CHECK_CIRCLE} width="16" height="16" />{"Search index rebuilt"}</p> }
            if let Some(error) = &*action_error { <InlineError message="Could not rebuild search index" code="FTS_REBUILD" details={error.clone()} /> }
        </section>
    }
}
