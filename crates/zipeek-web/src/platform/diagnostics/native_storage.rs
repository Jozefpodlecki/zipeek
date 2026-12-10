use zipeek_ui::typography::Typography;
use zipeek_ui::button::IconButton;
use crate::platform::service_hooks::use_database_service;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use super::storage_view::{StoragePath, format_size};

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

#[function_component(NativeStorageInspector)]
pub fn native_storage_inspector(props: &NativeStorageProps) -> Html {
    let kind = props.kind;
    let native_database = use_database_service();
    let state = use_state(|| NativeStorageState::Loading);
    let action_error = use_state(|| None::<String>);
    let request_generation = use_mut_ref(|| 0_u64);
    let mounted = use_mut_ref(|| true);
    {
        let state = state.clone();
        let generation = request_generation.clone();
        let mounted = mounted.clone();
        let native_database = native_database.clone();
        use_effect_with(kind, move |_| {
            *mounted.borrow_mut() = true;
            let id = {
                let mut current = generation.borrow_mut();
                *current = current.wrapping_add(1);
                *current
            };
            let active = generation.clone();
            let mounted_for_task = mounted.clone();
            let native_database = native_database.clone();
            spawn_local(async move {
                let result = match kind {
                    DatabaseKind::Personal => native_database.personal_storage_info().await,
                    DatabaseKind::Dictionary => native_database.dictionary_storage_info().await,
                };
                if *mounted_for_task.borrow() && *active.borrow() == id {
                    state.set(match result {
                        Ok(info) => NativeStorageState::Ready(info),
                        Err(error) => NativeStorageState::Failed(error.to_string()),
                    });
                }
            });
            move || {
                *mounted.borrow_mut() = false;
                let mut current = generation.borrow_mut();
                *current = current.wrapping_add(1);
            }
        });
    }
    let refresh = {
        let state = state.clone();
        let generation = request_generation.clone();
        let mounted = mounted.clone();
        let native_database = native_database.clone();
        Callback::from(move |_: MouseEvent| {
            let native_database = native_database.clone();
            let id = {
                let mut current = generation.borrow_mut();
                *current = current.wrapping_add(1);
                *current
            };
            state.set(NativeStorageState::Loading);
            let state = state.clone();
            let generation = generation.clone();
            let mounted = mounted.clone();
            let native_database = native_database.clone();
            spawn_local(async move {
                let result = match kind {
                    DatabaseKind::Personal => native_database.personal_storage_info().await,
                    DatabaseKind::Dictionary => native_database.dictionary_storage_info().await,
                };
                if *mounted.borrow() && *generation.borrow() == id {
                    state.set(match result {
                        Ok(info) => NativeStorageState::Ready(info),
                        Err(error) => NativeStorageState::Failed(error.to_string()),
                    });
                }
            });
        })
    };
    let reveal = {
        let action_error = action_error.clone();
        let mounted = mounted.clone();
        let native_database = native_database.clone();
        Callback::from(move |_: MouseEvent| {
            let native_database = native_database.clone();
            let action_error = action_error.clone();
            let mounted = mounted.clone();
            action_error.set(None);
            spawn_local(async move {
                let result = match kind {
                    DatabaseKind::Personal => native_database.personal_storage_reveal().await,
                    DatabaseKind::Dictionary => native_database.dictionary_storage_reveal().await,
                };
                if let Err(error) = result {
                    if *mounted.borrow() {
                        action_error.set(Some(error.to_string()));
                    }
                }
            });
        })
    };
    let personal = kind == DatabaseKind::Personal;
    let refresh_label = format!("Refresh {} details", kind.title().to_lowercase());
    let loading = matches!(&*state, NativeStorageState::Loading);
    html! {
        <section data-debug-native-storage={personal.then_some("")} data-debug-dictionary-storage={(!personal).then_some("")} class="space-y-3 rounded-xl border border-line bg-raised p-4">
            <div class="flex items-center justify-between gap-3">
                <h3 class={Typography::Heading.class()}>{kind.title()}</h3>
                <IconButton on_click={refresh} label={refresh_label.clone()} title={refresh_label} disabled={loading} class="inline-flex size-10 items-center justify-center rounded-lg border border-line" icon={IconData::LUCIDE_REFRESH_CW} width="18" height="18" icon_class={if loading { "animate-spin motion-reduce:animate-none" } else { "" }} />
            </div>
            {match &*state {
                NativeStorageState::Loading => html! { <p role="status" class={Typography::BodyMuted.class()}>{"Reading database location…"}</p> },
                NativeStorageState::Failed(error) => html! { <p role="alert" class="text-sm text-danger">{error}</p> },
                NativeStorageState::Ready(info) => html! {
                    <dl class="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-4 gap-y-2 text-sm">
                        <dt class="text-muted">{"Path"}</dt>
                        <dd class="min-w-0" data-personal-db-path={personal.then_some("")} data-dictionary-db-path={(!personal).then_some("")}>
                            <StoragePath path={info.path.clone()} action={reveal} icon={IconData::LUCIDE_FOLDER_OPEN} label={format!("Show {} in file manager", kind.title().to_lowercase())} />
                        </dd>
                        <dt class="text-muted">{"Status"}</dt>
                        <dd>{if info.exists { "Present" } else if personal { "Not created yet" } else { "Missing" }}</dd>
                        <dt class="text-muted">{"Size"}</dt>
                        <dd data-personal-db-size={personal.then_some("")} data-dictionary-db-size={(!personal).then_some("")}>{format_size(info.size_bytes)}</dd>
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
