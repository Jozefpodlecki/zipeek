use super::{managed::DesktopServicesSettings, provider::RemoteProviderSettings};
use yew::prelude::*;
use zipeek_services::RuntimeKind;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct ServicesSettingsProps {
    pub runtime: RuntimeKind,
}

#[function_component(ServicesSettings)]
pub fn services_settings(props: &ServicesSettingsProps) -> Html {
    html! {
        <section data-component="services-settings" class="min-w-0 space-y-4 rounded-2xl border border-line bg-surface p-4 sm:p-5"
            aria-labelledby="services-settings-heading">
            <h2 id="services-settings-heading" class={Typography::Subheading.class()}>{"Services"}</h2>
            <RemoteProviderSettings runtime={props.runtime} />
            if props.runtime.supports_managed_services() {
                <DesktopServicesSettings />
            }
        </section>
    }
}
