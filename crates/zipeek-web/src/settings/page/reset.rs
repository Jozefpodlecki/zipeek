use crate::shared::ui::ConfirmationIntent;
use crate::app::request_app_reset;
use crate::platform::browser::use_browser_window;
use crate::shared::ui::ConfirmationDialog;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::feedback::*;
use zipeek_ui::layout::*;
use zipeek_ui::typography::Typography;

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
        <section
            class="space-y-4 rounded-2xl border border-line bg-surface p-5"
            aria-labelledby="reset-app-heading"
            data-component="reset-settings"
        >
            <h2
                id="reset-app-heading"
                class={Typography::Subheading.class()}
            >{"Reset app"}</h2>
            <ResponsiveGrid style={GridStyle::TwoColumns}>
                <div class="space-y-2 rounded-lg border border-line p-4"><h3 class={Typography::SmallHeading.class()}>{"Removed"}</h3>{for ["Preferences", "Learning progress", "Word Sets and exclusions", "Saved sessions and personal snapshots"].into_iter().map(|label| html!{
                    <p class="flex items-center gap-2 text-sm text-muted">
                        <Icon
                            data={IconData::LUCIDE_MINUS}
                            width="16px"
                        />
                        {label}
                    </p>
                })}</div>
                <div class="space-y-2 rounded-lg border border-line p-4"><h3 class={Typography::SmallHeading.class()}>{"Preserved"}</h3>{for ["Dictionary and grammar", "Downloaded model files", "Exported backups"].into_iter().map(|label| html!{
                    <p class="flex items-center gap-2 text-sm text-muted">
                        <Icon
                            data={IconData::LUCIDE_CHECK}
                            width="16px"
                        />
                        {label}
                    </p>
                })}</div>
            </ResponsiveGrid>
            <div class="flex justify-end border-t border-line pt-3"><Button on_click={on_open} disabled={*busy} class="inline-flex min-h-9 items-center gap-2 rounded-lg border border-line px-3 text-sm font-semibold hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50" data={DataAttributes::default().with("data-reset-app", "")}><Icon data={IconData::LUCIDE_TRASH_2} width="18px"/>{"Reset app"}</Button></div>
            if let Some(message) = &*error { <StatusNotice kind={StatusKind::Error} message={message.clone()}/> }
            if *open { <ConfirmationDialog intent={ConfirmationIntent::Destructive} title="Reset Zipeek?" description="Permanently remove personal data and return to onboarding? Close other Zipeek windows first. Dictionary files, models and exported backups are kept. This cannot be undone." confirm_label="Reset" on_cancel={on_cancel} on_confirm={on_reset} busy={*busy} confirm_test_id={Some(AttrValue::from("reset-app"))}/> }
        </section>
    }
}
