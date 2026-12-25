use yew::prelude::*;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct GenerationStatusProps {
    pub busy: bool,
    pub phase: String,
    pub error: String,
}

#[function_component(GenerationStatus)]
pub fn generation_status(props: &GenerationStatusProps) -> Html {
    html! {
        <>
            if props.busy {
                <div
                    role="status"
                    data-image-generation-progress=""
                    class="rounded-xl border border-line bg-raised p-5"
                >
                    <p class={Typography::Heading.class()}>{"Preparing your picture question"}</p>
                    <p class="mt-2 text-sm text-muted">{&props.phase}</p>
                    <p class="mt-2 text-xs text-muted">
                        {"AI and image generation can take some time. This page updates as work progresses."}
                    </p>
                </div>
            }
            if !props.error.is_empty() {
                <p
                    role="alert"
                    class="rounded-xl border border-danger-border bg-danger-surface p-4 text-danger"
                >
                    {&props.error}
                </p>
            }
        </>
    }
}
