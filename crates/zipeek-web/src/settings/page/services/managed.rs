use yew::prelude::*;

use crate::platform::service_hooks::{use_ai_service, use_image_service, use_local_speech_status};

use super::super::external_service::ExternalAiServicePanel;
use super::super::native_services::NativeServicePanel;

#[function_component(DesktopServicesSettings)]
pub fn desktop_services_settings() -> Html {
    let ai = use_ai_service(true);
    let image = use_image_service(true);
    let speech = use_local_speech_status(true);

    html! {
        <section data-component="desktop-services-settings" class="min-w-0 space-y-4" aria-labelledby="desktop-services-heading">
            <h3 id="desktop-services-heading" class="px-1 text-xs font-semibold text-muted">{"Managed services"}</h3>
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
