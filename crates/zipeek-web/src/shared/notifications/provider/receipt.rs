use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::clipboard::copy_hanzi;
use zipeek_services::file_export::ExportReceipt;

use crate::platform::browser::use_browser_navigator;
use crate::platform::service_hooks::use_native_file_export;
use crate::shared::notifications::use_notification_service;

#[derive(Properties, PartialEq)]
pub(super) struct ReceiptProps {
    pub receipt: ExportReceipt,
}

#[function_component(ReceiptActions)]
pub(super) fn receipt_actions(props: &ReceiptProps) -> Html {
    let native = use_native_file_export();
    let navigator = use_browser_navigator();
    let service = use_notification_service();
    let path = props.receipt.path.clone();
    let reveal = {
        let service = service.clone();
        let path = path.clone();
        Callback::from(move |_: MouseEvent| {
            let native = native.clone();
            let path = path.clone();
            let service = service.clone();
            spawn_local(async move {
                if let Err(error) = native.reveal(&path).await {
                    service.error(error.to_string());
                }
            });
        })
    };
    let copy = {
        let clipboard = navigator.clipboard();
        let path = path.clone();
        Callback::from(move |_: MouseEvent| {
            let clipboard = clipboard.clone();
            let path = path.clone();
            let service = service.clone();
            spawn_local(async move {
                let result = copy_hanzi(&clipboard, path.as_str()).await;
                match result {
                    Ok(()) => service.success("Path copied"),
                    Err(_) => service.error("Could not copy export path"),
                }
            });
        })
    };
    let reveal_title = format!("Show {} in folder", path.as_str());
    html! {
        <div class="mt-2 flex min-w-0 items-center gap-1">
            <button
                type="button"
                onclick={reveal}
                title={reveal_title}
                aria-label="Show exported file in folder"
                class="flex min-w-0 flex-1 items-center gap-1.5 rounded p-1 text-left text-xs text-muted hover:bg-raised hover:text-ink focus-visible:outline-2 focus-visible:outline-accent"
            >
                <Icon
                    data={IconData::LUCIDE_FOLDER_OPEN}
                    width="15"
                    height="15"
                    class="shrink-0"
                />
                <span class="break-all underline">{path.as_str()}</span>
            </button>
            <button
                type="button"
                onclick={copy}
                title="Copy path"
                aria-label="Copy export path"
                class="grid size-8 shrink-0 place-items-center rounded hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
            >
                <Icon data={IconData::LUCIDE_COPY} width="15" height="15" />
            </button>
        </div>
    }
}
