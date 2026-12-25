use super::storage_view::*;
use crate::platform::service_hooks::use_database_service;
use crate::shared::request_lifecycle::use_request_scope;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::button::IconButton;
use zipeek_ui::typography::Typography;

use zipeek_services::database::DatabaseStorageInfo;

#[derive(Clone, PartialEq)]
enum NativeStorageState {
    Loading,
    Ready(DatabaseStorageInfo),
    Failed(String),
}

#[derive(Clone, Copy, PartialEq)]
pub enum DatabaseKind {
    Personal,
    Dictionary,
}

impl DatabaseKind {
    fn title(self) -> &'static str {
        match self {
            Self::Personal => "Personal database",
            Self::Dictionary => "Dictionary database",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct NativeStorageProps {
    pub kind: DatabaseKind,
}

#[hook]
fn use_native_storage(
    kind: DatabaseKind,
) -> (
    UseStateHandle<NativeStorageState>,
    UseStateHandle<Option<String>>,
    Callback<MouseEvent>,
    Callback<MouseEvent>,
) {
    let database = use_database_service();
    let state = use_state(|| NativeStorageState::Loading);
    let action_error = use_state(|| None::<String>);
    let revision = use_state_eq(|| 0_u64);
    let requests = use_request_scope();
    let reveals = use_request_scope();
    {
        let state = state.clone();
        let requests = requests.clone();
        let reveals = reveals.clone();
        let action_error = action_error.clone();
        use_effect_with(
            (kind, database.clone(), *revision),
            move |(kind, database, _)| {
                let ticket = requests.begin();
                reveals.invalidate();
                action_error.set(None);
                state.set(NativeStorageState::Loading);
                let kind = *kind;
                let database = database.clone();
                spawn_local(async move {
                    let result = match kind {
                        DatabaseKind::Personal => database.personal_storage_info().await,
                        DatabaseKind::Dictionary => database.dictionary_storage_info().await,
                    };
                    if ticket.complete() {
                        state.set(match result {
                            Ok(info) => NativeStorageState::Ready(info),
                            Err(error) => NativeStorageState::Failed(error.to_string()),
                        });
                    }
                });
                move || {
                    requests.invalidate();
                    reveals.invalidate();
                }
            },
        );
    }
    let refresh = Callback::from(move |_: MouseEvent| revision.set((*revision).wrapping_add(1)));
    let reveal = {
        let action_error = action_error.clone();
        Callback::from(move |_: MouseEvent| {
            let database = database.clone();
            let action_error = action_error.clone();
            let ticket = reveals.begin();
            action_error.set(None);
            spawn_local(async move {
                let result = match kind {
                    DatabaseKind::Personal => database.personal_storage_reveal().await,
                    DatabaseKind::Dictionary => database.dictionary_storage_reveal().await,
                };
                if ticket.complete() {
                    if let Err(error) = result {
                        action_error.set(Some(error.to_string()));
                    }
                }
            });
        })
    };
    (state, action_error, refresh, reveal)
}

#[function_component(NativeStorageInspector)]
pub fn native_storage_inspector(props: &NativeStorageProps) -> Html {
    let kind = props.kind;
    let (state, action_error, refresh, reveal) = use_native_storage(kind);
    let personal = kind == DatabaseKind::Personal;
    let refresh_label = format!("Refresh {} details", kind.title().to_lowercase());
    let loading = matches!(&*state, NativeStorageState::Loading);
    html! {
        <section
            data-debug-native-storage={personal.then_some("")}
            data-debug-dictionary-storage={(!personal).then_some("")}
            class="space-y-3 rounded-xl border border-line bg-raised p-4"
        >
            <div class="flex items-center justify-between gap-3">
                <h3 class={Typography::Heading.class()}>{kind.title()}</h3>
                <IconButton
                    on_click={refresh}
                    label={refresh_label.clone()}
                    title={refresh_label}
                    disabled={loading}
                    class="inline-flex size-10 items-center justify-center rounded-lg border border-line"
                    icon={IconData::LUCIDE_REFRESH_CW}
                    width="18"
                    height="18"
                    icon_class={if loading { "animate-spin motion-reduce:animate-none" } else { "" }}
                />
            </div>
            {match &*state {
                NativeStorageState::Loading => html! {
                    <p
                        role="status"
                        class={Typography::BodyMuted.class()}
                    >
                        {"Reading database location…"}
                    </p>
                },
                NativeStorageState::Failed(error) => html! {
                    <p
                        role="alert"
                        class="text-sm text-danger"
                    >
                        {error}
                    </p>
                },
                NativeStorageState::Ready(info) => html! {
                    <dl class="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-4 gap-y-2 text-sm">
                        <dt class="text-muted">{"Path"}</dt>
                        <dd
                            class="min-w-0"
                            data-personal-db-path={personal.then_some("")}
                            data-dictionary-db-path={(!personal).then_some("")}
                        >
                            <StoragePath
                                path={info.path.clone()}
                                action={reveal}
                                icon={IconData::LUCIDE_FOLDER_OPEN}
                                label={format!("Show {} in file manager", kind.title().to_lowercase())}
                            />
                        </dd>
                        <dt class="text-muted">{"Status"}</dt>
                        <dd>{if info.exists { "Present" } else if personal { "Not created yet" } else { "Missing" }}</dd>
                        <dt class="text-muted">{"Size"}</dt>
                        <dd
                            data-personal-db-size={personal.then_some("")}
                            data-dictionary-db-size={(!personal).then_some("")}
                        >{format_size(info.size_bytes)}</dd>
                        <dt class="text-muted">{"Access"}</dt>
                        <dd>{if info.writable { "Read/write" } else { "Read-only" }}</dd>
                        <dt class="text-muted">{"WAL"}</dt>
                        <dd>{info.wal_size_bytes.map(|bytes| format_size(Some(bytes))).unwrap_or_else(|| "Not present".into())}</dd>
                        <dt class="text-muted">{"Modified"}</dt>
                        <dd>{info.modified_unix_seconds.map(super::storage_view::format_modified).unwrap_or_else(|| "Not available".into())}</dd>
                    </dl>
                },
            }}
            {if let Some(error) = &*action_error {
                html! { <p role="alert" class="text-sm text-danger">{error}</p> }
            } else { Html::default() }}
        </section>
    }
}
