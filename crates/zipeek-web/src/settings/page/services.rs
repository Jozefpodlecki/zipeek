use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::platform::service_hooks::use_ai_service;
use crate::app::hooks::use_app_environment;
use crate::platform::service_hooks::use_image_service;
use crate::platform::service_hooks::use_local_speech_status;

use super::native_services::NativeServicePanel;
use super::external_service::ExternalAiServicePanel;

#[function_component(DesktopServicesSettings)]
pub(super) fn desktop_services_settings() -> Html {
    let environment = use_app_environment();
    let ai = use_ai_service();
    let image = use_image_service();
    let speech = use_local_speech_status();

    if !environment.is_desktop {
        return Html::default();
    }

    html! {
        <section data-component="desktop-services-settings" class="space-y-4" aria-labelledby="desktop-services-heading">
            <header class="flex flex-wrap items-center gap-3 rounded-2xl border border-line bg-surface p-5">
                <div class="flex items-center gap-2">
                    <Icon data={IconData::LUCIDE_SERVER} width="20px" height="20px" />
                    <h2 id="desktop-services-heading" class="text-xl font-semibold">{"Services"}</h2>
                </div>
                <p class="w-full text-sm text-muted">{"Manage local processes and check external inference endpoints."}</p>
            </header>
            <h3 class="px-1 text-xs font-semibold text-muted">{"Managed services"}</h3>
            <div class="space-y-3" data-managed-service-list="">
                <NativeServicePanel service={ai} />
                <NativeServicePanel service={image} />
                <NativeServicePanel service={speech} />
            </div>
            <h3 class="px-1 text-xs font-semibold text-muted">{"External services"}</h3>
            <ExternalAiServicePanel />
        </section>
    }
}
