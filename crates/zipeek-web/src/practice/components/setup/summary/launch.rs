use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_exercises::definition::ExternalService;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

#[derive(Properties, Clone, PartialEq)]
pub struct LaunchProps {
    pub start_error: Option<String>,
    pub gate_message: Option<String>,
    pub missing_service: Option<ExternalService>,
    pub on_retry_image: Callback<MouseEvent>,
    pub image_checking: bool,
}

#[function_component(PracticeLaunchNotice)]
pub fn practice_launch_notice(props: &LaunchProps) -> Html {
    if props.gate_message.is_none() && props.start_error.is_none() {
        return Html::default();
    }
    let settings = match props.missing_service {
        Some(ExternalService::AiText) => Some(("#/settings?section=ai", "Open AI settings")),
        Some(ExternalService::ImageGeneration) => {
            Some(("#/settings?section=images", "Open image settings"))
        }
        None => None,
    };
    let on_retry_image = props.on_retry_image.clone();
    html! {
        <div
            class="space-y-3"
            data-practice-summary-actions=""
        >
            if let Some(message) = &props.gate_message {
                <div
                    id="practice-start-gate"
                    role="status"
                    data-practice-start-gate=""
                    class="grid w-full grid-cols-[auto_minmax(0,1fr)] items-start gap-3 rounded-xl border border-line bg-raised px-3 py-3 text-sm text-ink"
                >
                    <span
                        class="mt-0.5"
                        aria-hidden="true"
                    >
                        <Icon
                            data={IconData::LUCIDE_INFO}
                            width="18px"
                            height="18px"
                        />
                    </span>
                    <span class="min-w-0">
                        {message.clone()}
                    </span>
                    if let Some((href, label)) = settings {
                        <div class="col-span-2 flex flex-wrap gap-2 sm:col-span-1 sm:col-start-2">
                        <a
                            {href}
                            class="inline-flex min-h-9 items-center rounded-lg border border-line bg-surface px-3 font-semibold text-ink no-underline hover:bg-raised focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                        >
                            {label}
                        </a>
                        if props.missing_service == Some(ExternalService::ImageGeneration) {
                            <Button
                                disabled={props.image_checking}
                                on_click={on_retry_image}
                                class="min-h-9 rounded-lg border border-line bg-surface px-3 font-semibold text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:opacity-50"
                                data={DataAttributes::default().with("data-practice-image-retry", "")}
                            >
                                {"Retry image service"}
                            </Button>
                        }
                        </div>
                    }
                </div>
            }
            if let Some(error) = &props.start_error {
                <p
                    role="alert"
                    class="text-sm text-danger"
                >
                    {format!("Could not start practice: {error}")}
                </p>
            }
        </div>
    }
}
