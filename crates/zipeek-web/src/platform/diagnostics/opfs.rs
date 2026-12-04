use crate::platform::storage::use_opfs_store;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::platform::storage::personal_data::{OpfsEntry, OpfsEntryKind};

#[derive(Clone, PartialEq)]
enum Listing {
    Idle,
    Loading,
    Ready(Vec<OpfsEntry>, bool),
    Failed(String),
}

#[function_component(OpfsInspector)]
pub fn opfs_inspector() -> Html {
    let cap_opfs_store = use_opfs_store();
    let listing = use_state(|| Listing::Idle);
    let request = use_mut_ref(|| 0_u64);
    {
        let listing = listing.clone();
        let request = request.clone();
        let opfs = cap_opfs_store.clone();
        use_effect_with((), move |_| {
            let id = {
                let mut current = request.borrow_mut();
                *current = current.wrapping_add(1);
                *current
            };
            listing.set(Listing::Loading);
            let pending = request.clone();
            let state = listing.clone();
            spawn_local(async move {
                let result = opfs.list_root().await.map_err(|error| error.to_string());
                if *pending.borrow() == id {
                    state.set(match result {
                        Ok(listing) => Listing::Ready(listing.entries, listing.truncated),
                        Err(message) => Listing::Failed(message),
                    });
                }
            });
            move || {
                let mut current = request.borrow_mut();
                *current = current.wrapping_add(1);
            }
        });
    }
    let refresh = {
        let opfs = cap_opfs_store.clone();
        let listing = listing.clone();
        let request = request.clone();
        Callback::from(move |_: MouseEvent| {
            if matches!(&*listing, Listing::Loading) {
                return;
            }
            let id = {
                let mut current = request.borrow_mut();
                *current = current.wrapping_add(1);
                *current
            };
            listing.set(Listing::Loading);
            let state = listing.clone();
            let pending = request.clone();
            let opfs = opfs.clone();
            spawn_local(async move {
                let result = opfs.list_root().await.map_err(|error| error.to_string());
                if *pending.borrow() == id {
                    state.set(match result {
                        Ok(listing) => Listing::Ready(listing.entries, listing.truncated),
                        Err(message) => Listing::Failed(message),
                    });
                }
            });
        })
    };
    let loading = matches!(&*listing, Listing::Loading);
    html! {
        <section data-debug-opfs="" class="space-y-4 rounded-xl border border-line bg-raised p-4">
            <div class="flex items-center justify-between gap-3">
                <h3 class="font-semibold">{"Origin-private files"}</h3>
                <button
                    type="button"
                    aria-label="Refresh OPFS files"
                    title="Refresh"
                    onclick={refresh}
                    disabled={loading}
                    class="inline-flex size-10 items-center justify-center rounded-lg border border-line focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
                >
                    <Icon data={IconData::LUCIDE_REFRESH_CW} width="18" height="18" class={if loading {"animate-spin motion-reduce:animate-none"} else {""}} />
                </button>
            </div>
            {match &*listing {
                Listing::Idle | Listing::Loading => html! { <p role="status" class="text-sm text-muted">{"Reading files…"}</p> },
                Listing::Failed(message) => html! { <p role="alert" class="text-sm text-red-400">{message}</p> },
                Listing::Ready(entries, _) if entries.is_empty() => html! { <p role="status" class="text-sm text-muted">{"No files or folders in the OPFS root."}</p> },
                Listing::Ready(entries, truncated) => html! {
                    <div class="space-y-2">
                        <p role="status" class="text-xs text-muted">{format!("{} entries{}", entries.len(), if *truncated {" (first 500)"} else {""})}</p>
                        <div class="max-h-[28rem] overflow-auto rounded-lg border border-line">
                            <table class="w-full text-left text-sm">
                                <thead class="sticky top-0 bg-raised"><tr><th class="p-3">{"Name"}</th><th class="p-3">{"Type"}</th></tr></thead>
                                <tbody>{for entries.iter().map(|entry| html! {
                                    <tr key={entry.name.clone()} class="border-t border-line">
                                        <td class="break-all p-3 font-mono">{&entry.name}</td>
                                        <td class="p-3 text-muted">{if entry.kind == OpfsEntryKind::Directory {"Folder"} else {"File"}}</td>
                                    </tr>
                                })}</tbody>
                            </table>
                        </div>
                    </div>
                },
            }}
        </section>
    }
}
