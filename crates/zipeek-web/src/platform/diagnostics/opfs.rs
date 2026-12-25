use crate::platform::storage::use_opfs_store;
use crate::shared::request_lifecycle::use_request_scope;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::button::IconButton;
use zipeek_ui::display::*;
use zipeek_ui::typography::Typography;

use crate::platform::storage::personal_data::*;

#[derive(Clone, PartialEq)]
enum Listing {
    Loading,
    Ready(Vec<OpfsEntry>, bool),
    Failed(String),
}

#[hook]
fn use_opfs_listing() -> (UseStateHandle<Listing>, Callback<MouseEvent>) {
    let opfs = use_opfs_store();
    let listing = use_state(|| Listing::Loading);
    let revision = use_state_eq(|| 0_u64);
    let requests = use_request_scope();
    {
        let listing = listing.clone();
        use_effect_with((opfs, *revision), move |(opfs, _)| {
            let ticket = requests.begin();
            listing.set(Listing::Loading);
            let opfs = opfs.clone();
            spawn_local(async move {
                let result = opfs.list_root().await;
                if ticket.complete() {
                    listing.set(match result {
                        Ok(listing) => Listing::Ready(listing.entries, listing.truncated),
                        Err(error) => Listing::Failed(error.to_string()),
                    });
                }
            });
            move || requests.invalidate()
        });
    }
    let refresh = Callback::from(move |_: MouseEvent| revision.set((*revision).wrapping_add(1)));
    (listing, refresh)
}

#[function_component(OpfsInspector)]
pub fn opfs_inspector() -> Html {
    let (listing, refresh) = use_opfs_listing();
    let loading = matches!(&*listing, Listing::Loading);
    html! {
        <section
            data-debug-opfs=""
            class="space-y-4 rounded-xl border border-line bg-raised p-4"
        >
            <div class="flex items-center justify-between gap-3">
                <h3 class={Typography::Heading.class()}>{"Origin-private files"}</h3>
                <IconButton
                    label="Refresh OPFS files"
                    title="Refresh"
                    on_click={refresh}
                    disabled={loading}
                    class="inline-flex size-10 items-center justify-center rounded-lg border border-line focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"
                    icon={IconData::LUCIDE_REFRESH_CW}
                    width="18"
                    height="18"
                    icon_class={if loading {"animate-spin motion-reduce:animate-none"} else {""}}
                />
            </div>
            {match &*listing {
                Listing::Loading => html! {
                    <p
                        role="status"
                        class={Typography::BodyMuted.class()}
                    >
                        {"Reading files…"}
                    </p>
                },
                Listing::Failed(message) => html! {
                    <p
                        role="alert"
                        class="text-sm text-danger"
                    >
                        {message}
                    </p>
                },
                Listing::Ready(entries, _) if entries.is_empty() => html! {
                    <p
                        role="status"
                        class={Typography::BodyMuted.class()}
                    >
                        {"No files or folders in the OPFS root."}
                    </p>
                },
                Listing::Ready(entries, truncated) => html! {
                    <div class="space-y-2">
                        <p
                            role="status"
                            class={Typography::Caption.class()}
                        >
                            {format!("{} entries{}", entries.len(), if *truncated {" (first 500)"} else {""})}
                        </p>
                        <div class="max-h-[28rem] overflow-auto rounded-lg border border-line">
                            <DataTable style={TableStyle::Standard}>
                                <thead class="sticky top-0 bg-raised">
                                    <tr>
                                        <th class="p-3">
                                            {"Name"}
                                        </th>
                                        <th class="p-3">
                                            {"Type"}
                                        </th>
                                    </tr>
                                </thead>
                                <tbody>{for entries.iter().map(|entry| html! {
                                    <tr
                                        key={entry.name.clone()}
                                        class="border-t border-line"
                                    >
                                        <td class="break-all p-3 font-mono">
                                            {&entry.name}
                                        </td>
                                        <td class="p-3 text-muted">
                                            {if entry.kind == OpfsEntryKind::Directory {"Folder"} else {"File"}}
                                        </td>
                                    </tr>
                                })}</tbody>
                            </DataTable>
                        </div>
                    </div>
                },
            }}
        </section>
    }
}
