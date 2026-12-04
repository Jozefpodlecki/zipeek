use crate::app::request_app_reset;
use crate::platform::browser::use_browser_window;
use crate::shared::ui::ConfirmationDialog;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::status::{StatusKind, StatusNotice};

#[function_component(ResetSettings)]
pub fn reset_settings() -> Html {
    let cap_window = use_browser_window();
    let error = use_state(|| None::<String>);
    let busy = use_state(|| false);
    let open = use_state(|| false);
    let pending = use_mut_ref(|| false);
    let on_open = {
        let open = open.clone();
        Callback::from(move |_| open.set(true))
    };
    let on_cancel = {
        let open = open.clone();
        Callback::from(move |()| open.set(false))
    };
    let on_reset = {
        let window = cap_window.clone();
        let error = error.clone();
        let busy = busy.clone();
        let pending = pending.clone();
        let open = open.clone();
        Callback::from(move |()| {
            if *pending.borrow() {
                return;
            }
            *pending.borrow_mut() = true;
            busy.set(true);
            error.set(None);
            if let Err(message) = request_app_reset(&window) {
                error.set(Some(message));
                *pending.borrow_mut() = false;
                busy.set(false);
                open.set(false);
            }
        })
    };
    html! {
        <section class="space-y-4 rounded-2xl border border-line bg-surface p-5" aria-labelledby="reset-app-heading" data-component="reset-settings">
            <h2 id="reset-app-heading" class="text-xl font-semibold">{"Reset app"}</h2>
            <div class="grid gap-3 sm:grid-cols-2">
                <div class="space-y-2 rounded-lg border border-line p-4"><h3 class="text-sm font-semibold">{"Removed"}</h3>{for ["Preferences", "Learning progress", "Word Sets and exclusions", "Saved sessions and personal snapshots"].into_iter().map(|label| html!{<p class="flex items-center gap-2 text-sm text-muted"><Icon data={IconData::LUCIDE_MINUS} width="16px"/>{label}</p>})}</div>
                <div class="space-y-2 rounded-lg border border-line p-4"><h3 class="text-sm font-semibold">{"Preserved"}</h3>{for ["Dictionary and grammar", "Downloaded model files", "Exported backups"].into_iter().map(|label| html!{<p class="flex items-center gap-2 text-sm text-muted"><Icon data={IconData::LUCIDE_CHECK} width="16px"/>{label}</p>})}</div>
            </div>
            <div class="flex justify-end border-t border-line pt-3"><button type="button" onclick={on_open} disabled={*busy} data-reset-app="" class="inline-flex min-h-9 items-center gap-2 rounded-lg border border-line px-3 text-sm font-semibold hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50"><Icon data={IconData::LUCIDE_TRASH_2} width="18px"/>{"Reset app"}</button></div>
            if let Some(message) = &*error { <StatusNotice kind={StatusKind::Error} message={message.clone()}/> }
            if *open { <ConfirmationDialog title="Reset Zipeek?" description="Permanently remove personal data and return to onboarding? Close other Zipeek windows first. Dictionary files, models and exported backups are kept. This cannot be undone." confirm_label="Reset" on_cancel={on_cancel} on_confirm={on_reset} busy={*busy} confirm_test_id={Some(AttrValue::from("reset-app"))}/> }
        </section>
    }
}
