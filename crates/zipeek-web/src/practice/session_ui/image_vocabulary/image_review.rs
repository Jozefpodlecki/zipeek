use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::typography::Typography;

#[derive(Properties, PartialEq)]
pub struct ImageReviewProps {
    pub prompt: String,
    pub on_approve: Callback<MouseEvent>,
    pub image_loaded: bool,
    pub image_failed: bool,
}

#[function_component(ImageReview)]
pub fn image_review(props: &ImageReviewProps) -> Html {
    html! {
        <div
            data-image-review="true"
            class="rounded-xl border border-line p-4 space-y-3"
        >
            <p
                class={Typography::SmallHeading.class()}
            >
                {"Review this generated image"}
            </p>
            <p
                class={Typography::BodyMuted.class()}
            >
                {"Does it clearly show the requested subject(s)? If not, generate another image. The question cannot be answered until you approve the picture."}
            </p>
            <p
                class={Typography::Caption.class()}
            >
                {&props.prompt}
            </p>
            if props.image_failed {
                <p
                    data-image-review-error="true"
                    role="alert"
                >{"The generated image could not be loaded. Generate another scene."}</p>
            } else if !props.image_loaded {
                <p
                    data-image-review-loading="true"
                    role="status"
                >{"Loading generated image…"}</p>
            }
            <Button
                disabled={!props.image_loaded || props.image_failed}
                on_click={props.on_approve.clone()}
                class="rounded-lg bg-brand-action px-4 py-2 text-white disabled:opacity-50"
                data={DataAttributes::default().with("data-image-review-approve", "true")}
            >
                {"Approve image and start"}
            </Button>
        </div>
    }
}
