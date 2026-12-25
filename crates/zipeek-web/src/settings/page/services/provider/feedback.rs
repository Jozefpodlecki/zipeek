use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_application::service_providers::AiProvider;

use super::state::ProviderFeedback;

pub fn render_provider_feedback(feedback: &ProviderFeedback) -> Html {
    let (status, role, icon, color, message) = match feedback {
        ProviderFeedback::Failed(error) => (
            "error",
            "alert",
            IconData::LUCIDE_ALERT_TRIANGLE,
            "text-danger",
            error.to_string(),
        ),
        ProviderFeedback::Saved(AiProvider::Remote { host }) => (
            "saved",
            "status",
            IconData::LUCIDE_CHECK,
            "text-muted",
            format!(
                "Host preference saved: {}. Not connected.",
                host.https_origin()
            ),
        ),
        ProviderFeedback::Saved(_) => (
            "saved",
            "status",
            IconData::LUCIDE_CHECK,
            "text-muted",
            "Preference saved. Active services are unchanged.".to_owned(),
        ),
    };
    html! {
        <p
            data-remote-provider-feedback={status}
            {role}
            class={classes!("flex", "items-start", "gap-2", "text-xs", color)}
        >
            <span
                aria-hidden="true"
                class="shrink-0"
            ><Icon data={icon} width="16px" height="16px" /></span>
            <span class="min-w-0 break-words">{message}</span>
        </p>
    }
}
