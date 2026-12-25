use crate::platform::service_hooks::*;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::button::*;

use super::super::native_services::NativeServicePanel;
use super::startup::ServiceStartupSettings;

#[derive(Properties, PartialEq)]
pub struct DesktopServicesSettingsProps {
    pub active: bool,
}

#[function_component(DesktopServicesSettings)]
pub fn desktop_services_settings(props: &DesktopServicesSettingsProps) -> Html {
    let services = [
        use_ai_service(),
        use_image_service(),
        use_local_speech_status(),
    ];
    if !props.active {
        return Html::default();
    }
    let running = services
        .iter()
        .filter(|service| service.is_running())
        .count();
    let refreshable = services
        .iter()
        .filter(|service| service.can_refresh())
        .map(|service| service.refresh.clone())
        .collect::<Vec<_>>();
    let refresh_disabled = refreshable.is_empty();
    let on_refresh = Callback::from(move |_: MouseEvent| {
        for refresh in &refreshable {
            refresh.emit(());
        }
    });
    html! {
        <section
            data-component="desktop-services-settings"
            class="min-w-0 space-y-3"
            aria-labelledby="desktop-services-heading"
        >
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="min-w-0 space-y-1">
                    <h3
                        id="desktop-services-heading"
                        class="font-semibold text-ink"
                    >{"Managed services"}</h3>
                    <p
                        data-managed-service-summary=""
                        role="status"
                        class="text-xs text-muted"
                    >
                        {format!("{running} of {} services running", services.len())}
                    </p>
                </div>
                <Button
                    class="inline-flex min-h-11 items-center gap-2 max-lg:min-h-12"
                    variant={ButtonVariant::CompactSecondary}
                    disabled={refresh_disabled}
                    on_click={on_refresh}
                    label="Refresh all managed services"
                >
                    <Icon
                        data={IconData::LUCIDE_REFRESH_CW}
                        width="16px"
                        height="16px"
                    />
                    {"Refresh all"}
                </Button>
            </div>
            <ServiceStartupSettings />
            <div
                class="space-y-2"
                data-managed-service-list=""
            >
                {for services.into_iter().map(|service| {
                    let key = service.name();
                    html! { <NativeServicePanel {key} {service} /> }
                })}
            </div>
        </section>
    }
}
