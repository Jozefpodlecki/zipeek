use crate::shared::request_lifecycle::use_request_scope;
use crate::platform::service_hooks::use_database_service;
use zipeek_plugin_web::presentation::InlineError;
use serde::Deserialize;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_db::contracts::NativeFtsExtension;
use zipeek_services::database::DatabaseService;
use zipeek_ui::button::*;
use zipeek_ui::layout::DisclosurePanel;
use zipeek_ui::typography::Typography;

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
    Ok(Snapshot { settings, dirty })
}

#[derive(Properties, PartialEq)]
pub struct FtsDiagnosticsProps {
    pub extension: NativeFtsExtension,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Idle,
    Checking,
    Confirming,
    Rebuilding,
}

#[derive(Clone, PartialEq)]
struct FtsState {
    operation: Operation,
    revision: u64,
    database: Option<DatabaseService>,
    snapshot: Option<Result<Snapshot, String>>,
    rebuild_result: Option<Result<(), String>>,
}

impl Default for FtsState {
    fn default() -> Self {
        Self {
            operation: Operation::Idle,
            revision: 0,
            database: None,
            snapshot: None,
            rebuild_result: None,
        }
    }
}

enum Action {
    Reset(DatabaseService),
    Refresh,
    Rebuild,
    Cancel,
    Complete(u64, Result<Snapshot, String>, Option<Result<(), String>>),
}

impl Reducible for FtsState {
    type Action = Action;
    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            Action::Reset(database) => {
                next = Self::default();
                next.operation = Operation::Checking;
                next.database = Some(database);
                next.revision = self.revision.wrapping_add(1);
            }
            Action::Refresh
                if matches!(next.operation, Operation::Idle | Operation::Confirming) =>
            {
                next.operation = Operation::Checking;
                next.revision = next.revision.wrapping_add(1);
            }
            Action::Rebuild if next.operation == Operation::Idle => {
                next.operation = Operation::Confirming
            }
            Action::Rebuild if next.operation == Operation::Confirming => {
                next.operation = Operation::Rebuilding;
                next.rebuild_result = None;
                next.revision = next.revision.wrapping_add(1);
            }
            Action::Cancel if next.operation == Operation::Confirming => {
                next.operation = Operation::Idle
            }
            Action::Complete(revision, snapshot, rebuild_result) if revision == next.revision => {
                next.operation = Operation::Idle;
                next.snapshot = Some(snapshot);
                if rebuild_result.is_some() {
                    next.rebuild_result = rebuild_result;
                }
            }
            _ => return self,
        }
        Rc::new(next)
    }
}

#[hook]
fn use_fts_controller(extension: &NativeFtsExtension) -> UseReducerHandle<FtsState> {
    let database = use_database_service();
    let state = use_reducer_eq(FtsState::default);
    let requests = use_request_scope();

    {
        let state = state.clone();
        let requests = requests.clone();
        use_effect_with(
            (database.clone(), extension.clone()),
            move |(database, _)| {
                state.dispatch(Action::Reset(database.clone()));
                move || requests.invalidate()
            },
        );
    }
    {
        let state = state.clone();
        use_effect_with(
            (state.database.clone(), state.revision, state.operation),
            move |(database, revision, operation)| {
                let ticket = requests.begin();
                if let Some(database) = database
                    .as_ref()
                    .filter(|_| matches!(operation, Operation::Checking | Operation::Rebuilding))
                {
                    let database = database.clone();
                    let revision = *revision;
                    let rebuild = *operation == Operation::Rebuilding;
                    spawn_local(async move {
                        if !ticket.is_current() {
                            return;
                        }
                        let rebuilt = if rebuild {
                            Some(
                                database
                                    .rebuild_fts()
                                    .await
                                    .map_err(|error| error.to_string()),
                            )
                        } else {
                            None
                        };
                        let result = snapshot(&database).await;
                        if ticket.complete() {
                            state.dispatch(Action::Complete(revision, result, rebuilt));
                        }
                    });
                }
                move || requests.invalidate()
            },
        );
    }
    state
}

#[function_component(FtsDiagnostics)]
pub fn fts_diagnostics(props: &FtsDiagnosticsProps) -> Html {
    let state = use_fts_controller(&props.extension);
    let busy = matches!(state.operation, Operation::Checking | Operation::Rebuilding);
    let rebuilding = state.operation == Operation::Rebuilding;
    let confirm = state.operation == Operation::Confirming;
    let refresh = {
        let state = state.clone();
        Callback::from(move |_| state.dispatch(Action::Refresh))
    };
    let rebuild = {
        let state = state.clone();
        Callback::from(move |_| state.dispatch(Action::Rebuild))
    };
    let cancel = {
        let state = state.clone();
        Callback::from(move |_| state.dispatch(Action::Cancel))
    };
    html! {
        <section
            class="mt-5 min-w-0 space-y-3 border-t border-line pt-4"
            data-component="fts-diagnostics"
        >
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h4 class={Typography::Heading.class()}>{"Full-text search"}</h4>
                <IconButton
                    variant={ButtonVariant::IconOutline}
                    icon={IconData::LUCIDE_REFRESH_CW}
                    label="Refresh search diagnostics"
                    title="Refresh"
                    on_click={refresh}
                    disabled={busy}
                    class="disabled:opacity-50"
                    icon_class={if busy { "animate-spin motion-reduce:animate-none" } else { "" }}
                />
            </div>
            if busy { <p role="status" class={Typography::BodyMuted.class()}>{if rebuilding { "Rebuilding search index…" } else { "Checking search index…" }}</p> }
            if let Some(Err(error)) = &state.snapshot { <InlineError message="Search diagnostics unavailable" code="FTS_DIAGNOSTICS" details={error.clone()} /> }
            if let Some(Ok(data)) = &state.snapshot {
                <dl class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] gap-2 text-sm">
                    <dt class="text-muted">
                        {"Extension"}
                    </dt>
                    <dd class="text-success">
                        {"Loaded"}
                    </dd>
                    <dt class="text-muted">
                        {"Index"}
                    </dt>
                    <dd class={if data.dirty == 0 { "text-success" } else { "text-warning" }}>
                        {if data.dirty == 0 { "Current" } else { "Rebuild recommended" }}
                    </dd>
                    <dt class="text-muted">
                        {"Pending updates"}
                    </dt>
                    <dd class="tabular-nums">
                        {data.dirty}
                    </dd>
                </dl>
                <DisclosurePanel
                    class="text-xs text-muted"
                    summary_class="cursor-theme-pointer"
                    summary={html! {{"Technical details"}}}
                >
                    <p class="break-all py-2">{&props.extension.path}</p>
                    <p class="pb-2">
                        {format!("Extension version: {}", props.extension.version.as_deref().unwrap_or("Unknown"))}
                    </p>
                    <dl class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] gap-2">
                        {for data.settings.iter().map(|setting| html! {
                            <>
                                <dt class="break-all">
                                    {&setting.name}
                                </dt>
                                <dd class="break-all">
                                    {&setting.value}
                                </dd>
                            </>
                        })}
                    </dl>
                </DisclosurePanel>
                <div class="flex flex-wrap items-center gap-2">
                    <Button
                        variant={ButtonVariant::CompactSecondary}
                        on_click={rebuild}
                        disabled={busy}
                    >
                        <>{if confirm { "Confirm rebuild" } else { "Rebuild index" }}</>
                    </Button>
                    if confirm { <Button variant={ButtonVariant::CompactOutline} on_click={cancel}>{"Cancel"}</Button> }
                </div>
                if confirm { <p class={Typography::Caption.class()}>{"Searches may be delayed during rebuild. No lexical entries are deleted."}</p> }
            }
            if matches!(&state.rebuild_result, Some(Ok(()))) && !busy { <p role="status" class="flex items-center gap-2 text-sm text-success"><Icon data={IconData::LUCIDE_CHECK_CIRCLE} width="16" height="16" />{"Search index rebuilt"}</p> }
            if let Some(Err(error)) = &state.rebuild_result { <InlineError message="Could not rebuild search index" code="FTS_REBUILD" details={error.clone()} /> }
        </section>
    }
}
