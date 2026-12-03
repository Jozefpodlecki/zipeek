use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use zipeek_services::database::PersonalStorageInfo;

use crate::app::hooks::use_app_environment;

#[derive(Clone, PartialEq)]
enum NativeStorageState {
    Loading,
    Ready(PersonalStorageInfo),
    Failed(String),
}

#[function_component(NativeStorageInspector)]
pub(super) fn native_storage_inspector() -> Html {
    let native_database = use_app_environment().services.database();
    let state = use_state(|| NativeStorageState::Loading);
    let action_error = use_state(|| None::<String>);
    let request_generation = use_mut_ref(|| 0_u64);
    let mounted = use_mut_ref(|| true);
    {
        let state = state.clone();
        let generation = request_generation.clone();
        let mounted = mounted.clone();
        let native_database = native_database.clone();
        use_effect_with((), move |_| {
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
                let result = native_database.personal_storage_info().await;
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
                let result = native_database.personal_storage_info().await;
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
                if let Err(error) = native_database.personal_storage_reveal().await {
                    if *mounted.borrow() {
                        action_error.set(Some(error.to_string()));
                    }
                }
            });
        })
    };
    html! {
        <section data-debug-native-storage="" class="space-y-3 rounded-xl border border-line bg-raised p-4">
            <div class="flex items-center justify-between gap-3">
                <h3 class="font-semibold">{"Personal database (desktop)"}</h3>
                <button type="button" onclick={refresh} aria-label="Refresh native database details" title="Refresh native database details" disabled={matches!(&*state, NativeStorageState::Loading)}
                    class="inline-flex size-10 items-center justify-center rounded-lg border border-line">
                    <Icon data={IconData::LUCIDE_REFRESH_CW} width="18" height="18" class={if matches!(&*state, NativeStorageState::Loading) { "animate-spin motion-reduce:animate-none" } else { "" }} />
                </button>
            </div>
            {match &*state {
                NativeStorageState::Loading => html! { <p role="status" class="text-sm text-muted">{"Reading database location…"}</p> },
                NativeStorageState::Failed(error) => html! { <p role="alert" class="text-sm text-red-400">{error}</p> },
                NativeStorageState::Ready(info) => html! {
                    <div class="space-y-3 text-sm">
                        <dl class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-2">
                            <dt class="text-muted">{"Path"}</dt>
                            <dd class="break-all font-mono text-xs" data-personal-db-path="">{&info.path}</dd>
                            <dt class="text-muted">{"Status"}</dt>
                            <dd>{if info.exists { "Present" } else { "Not created yet" }}</dd>
                            <dt class="text-muted">{"Size"}</dt>
                            <dd data-personal-db-size="">{info.size_bytes.map(|bytes| format!("{bytes} bytes ({:.2} MiB)", bytes as f64 / 1_048_576.0)).unwrap_or_else(|| "Not available".into())}</dd>
                        </dl>
                        <button type="button" onclick={reveal}
                            class="inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-3 font-semibold hover:bg-surface">
                            <Icon data={IconData::LUCIDE_FOLDER_OPEN} width="18" height="18" />
                            {"Show in file manager"}
                        </button>
                    </div>
                },
            }}
            {if let Some(error) = &*action_error {
                html! { <p role="alert" class="text-sm text-red-400">{error}</p> }
            } else { Html::default() }}
        </section>
    }
}
