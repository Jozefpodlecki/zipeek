use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct SpotlightStatusProps {
    #[prop_or_default]
    pub error: Option<String>,
}

#[function_component(SpotlightStatus)]
pub(super) fn spotlight_status(props: &SpotlightStatusProps) -> Html {
    if let Some(error) = &props.error {
        html! {
            <p
                data-component="word-spotlight-status"
                data-state="error"
                role="alert"
                class="py-16 text-center text-sm text-red-500"
            >
                {error}
            </p>
        }
    } else {
        html! {
            <p
                data-component="word-spotlight-status"
                data-state="loading"
                role="status"
                class="py-16 text-center text-sm text-muted"
            >
                {"Loading vocabulary…"}
            </p>
        }
    }
}
