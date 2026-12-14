use yew::prelude::*;

use super::image_review::ImageReview;
use super::question_panel::ImageQuestionPanel;
use super::state::ImageVocabularyState;

#[derive(Properties, PartialEq)]
pub struct ImageSceneProps {
    pub session: ImageVocabularyState,
    pub on_approve: Callback<MouseEvent>,
    pub on_image_load: Callback<Event>,
    pub on_image_error: Callback<Event>,
    pub on_toggle: Callback<i32>,
    pub on_check: Callback<MouseEvent>,
}

#[function_component(ImageScene)]
pub fn image_scene(props: &ImageSceneProps) -> Html {
    let Some(url) = &props.session.image_url else {
        return Html::default();
    };
    html! {
        <div class="space-y-4">
            <img
                crossorigin="anonymous"
                key={url.clone()}
                src={url.clone()}
                alt="AI-generated visual vocabulary scene"
                data-practice-scene-image=""
                class="mx-auto max-h-[34rem] w-full rounded-xl object-contain"
                onload={props.on_image_load.clone()}
                onerror={props.on_image_error.clone()}
            />
            if props.session.approved {
                <ImageQuestionPanel
                    session={props.session.clone()}
                    on_toggle={props.on_toggle.clone()}
                    on_check={props.on_check.clone()}
                />
            } else {
                <ImageReview
                    prompt={props.session.scene_sentence.clone()}
                    image_loaded={props.session.image_loaded}
                    image_failed={props.session.image_failed}
                    on_approve={props.on_approve.clone()}
                />
            }
        </div>
    }
}
