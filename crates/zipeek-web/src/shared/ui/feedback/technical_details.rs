use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::clipboard::copy_hanzi;

use crate::platform::browser::use_browser_navigator;
use crate::shared::notifications::use_notification_service;

#[derive(Properties, PartialEq)]
pub struct TechnicalDetailsProps {
    pub code: &'static str,
    pub details: String,
}

#[function_component(TechnicalDetails)]
pub fn technical_details(props: &TechnicalDetailsProps) -> Html {
    let clipboard = use_browser_navigator().clipboard();
    let notifications = use_notification_service();
    let on_copy = {
        let text = format!("{}\n{}", props.code, props.details);
        Callback::from(move |_: MouseEvent| {
            let clipboard = clipboard.clone();
            let notifications = notifications.clone();
            let text = text.clone();
            spawn_local(async move {
                match copy_hanzi(&clipboard, &text).await {
                    Ok(()) => notifications.success("Diagnostics copied"),
                    Err(_) => notifications.error("Could not copy diagnostics"),
                }
            });
        })
    };
    html! {
        <details class="w-full min-w-0 border-t border-line pt-3 text-left text-sm text-muted" data-component="technical-details">
            <summary class="cursor-theme-pointer">{"Technical details"}</summary>
            <div class="mt-2 flex flex-wrap items-center justify-between gap-2">
                <code class="text-xs">{props.code}</code>
                <button
                    type="button"
                    onclick={on_copy}
                    class="inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-3 text-xs text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                >
                    <Icon data={IconData::LUCIDE_COPY} width="16px" height="16px" />
                    {"Copy details"}
                </button>
            </div>
            <pre class="mt-2 max-h-48 overflow-auto whitespace-pre-wrap break-words rounded-lg bg-raised p-3 text-xs" tabindex="0">
                {props.details.clone()}
            </pre>
        </details>
    }
}
