use crate::app::Route;
use std::collections::HashMap;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_services::maintenance::UpdatePhase;
use zipeek_ui::button::Button;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;

use super::super::*;

#[function_component(UpdateNotice)]
pub fn update_notice() -> Html {
    let maintenance = use_maintenance();
    let navigator = use_navigator();
    let route = use_route::<Route>();
    let on_review = Callback::from(move |_| {
        if let Some(navigator) = &navigator
            && let Err(error) = navigator
                .push_with_query(&Route::Settings, &HashMap::from([("section", "updates")]))
        {
            log::warn!("Could not open update settings: {error}");
        }
    });
    let Some(update) = &maintenance.state.update else {
        return Html::default();
    };
    if route == Some(Route::Settings)
        || update.version.is_none()
        || !matches!(
            update.phase,
            UpdatePhase::Available
                | UpdatePhase::Downloading
                | UpdatePhase::Verifying
                | UpdatePhase::Ready
                | UpdatePhase::Failed
        )
        || maintenance.state.hidden_version == update.version
    {
        return Html::default();
    }
    html! {
        <aside
            class="fixed bottom-4 right-4 z-[90] max-w-[calc(100vw-2rem)] rounded-2xl border border-accent/50 bg-canvas p-4 text-ink shadow-lg sm:w-96"
            aria-label="App update available"
            data-app-update-notice=""
        >
            <div class="flex items-start gap-3">
                <Icon
                    data={IconData::LUCIDE_DOWNLOAD}
                    width="20px"
                    height="20px"
                />
                <div class="min-w-0 flex-1 space-y-2">
                    <p class={Typography::Heading.class()}>{format!("Zipeek {} is available", update.version.as_deref().unwrap_or_default())}</p>
                    <p class={Typography::BodyMuted.class()}>{format!("Installed version: {}", update.current)}</p>
                    if let Some(notes) = &update.notes {
                        <p class="line-clamp-2 text-sm text-muted">{notes.chars().take(240).collect::<String>()}</p>
                    }
                    <p
                        class={Typography::BodyMuted.class()}
                        role="status"
                    >{
                        match update.phase {
                            UpdatePhase::Downloading => format!("Downloaded {}", bytes(update.received)),
                            UpdatePhase::Verifying => "Verifying the download".to_owned(),
                            UpdatePhase::Ready => "Verified and ready to install".to_owned(),
                            UpdatePhase::Failed => "Update needs attention. Open Settings to retry.".to_owned(),
                            _ => "Download and install when you are ready.".to_owned(),
                        }
                    }</p>
                    <div class={FlowStyle::WrappingRow.class()}>
                        <Button
                            class={BUTTON}
                            on_click={on_review}
                        >{"Download & install"}</Button>
                        <Button
                            class={BUTTON}
                            on_click={maintenance.later}
                        >{"Later"}</Button>
                    </div>
                </div>
            </div>
        </aside>
    }
}
