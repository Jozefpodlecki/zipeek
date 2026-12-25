use yew::prelude::*;
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct SpotlightStatusProps {
    #[prop_or_default]
    pub error: Option<String>,
    #[prop_or_default]
    pub on_retry: Option<Callback<MouseEvent>>,
}

#[function_component(SpotlightStatusView)]
pub fn spotlight_status(props: &SpotlightStatusProps) -> Html {
    if let Some(error) = &props.error {
        html! {
            <div
                data-component="word-spotlight-status"
                data-state="error"
                class="space-y-2 py-5 text-center"
            >
                <p
                    role="alert"
                    class={Typography::BodyMuted.class()}
                >{error}</p>
                if let Some(retry) = &props.on_retry {
                    <Button
                        class="rounded-lg border border-line px-3 py-1.5 text-sm text-accent"
                        on_click={retry.clone()}
                    >{"Retry"}</Button>
                }
            </div>
        }
    } else {
        html! {
            <p
                data-component="word-spotlight-status"
                data-state="loading"
                role="status"
                class="py-5 text-center text-sm text-muted"
            >
                {"Loading vocabulary…"}
            </p>
        }
    }
}
