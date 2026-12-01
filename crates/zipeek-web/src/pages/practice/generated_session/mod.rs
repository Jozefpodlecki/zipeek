mod image;
mod narrative;
mod order;
mod translation;

use crate::services::practice_generated::GeneratedInstance;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct GeneratedPracticeProps {
    pub raw: String,
    pub exercise_id: String,
    pub seed: u64,
    #[prop_or(false)]
    pub show_pinyin: bool,
    #[prop_or(false)]
    pub highlight_boundary_words: bool,
    #[prop_or(false)]
    pub play_source_audio: bool,
    pub on_scored: Callback<bool>,
    pub on_regenerate: Callback<MouseEvent>,
}

#[function_component(GeneratedPractice)]
pub fn generated_practice(props: &GeneratedPracticeProps) -> Html {
    let body = match GeneratedInstance::decode(&props.raw, &props.exercise_id) {
        Err(error) => {
            if props.exercise_id == "image-vocabulary" {
                html! {
                    <div role="alert" class="mx-auto max-w-xl space-y-3 rounded-2xl border border-line bg-surface p-5">
                        <p>{format!("The saved picture exercise is invalid: {error}")}</p>
                        <button type="button" class="min-h-11 rounded-lg bg-brand-action px-4 text-white"
                            onclick={props.on_regenerate.clone()}>{"Regenerate image"}</button>
                    </div>
                }
            } else {
                html! { <p role="alert">{format!("This generated exercise is invalid: {error}")}</p> }
            }
        }
        Ok(GeneratedInstance::StoryBuilder { content }) => html! {
            <narrative::StoryPractice key={props.raw.clone()} content={content} on_scored={props.on_scored.clone()} />
        },
        Ok(GeneratedInstance::ReadingComprehension { content }) => html! {
            <narrative::ReadingPractice key={props.raw.clone()} content={content} on_scored={props.on_scored.clone()} />
        },
        Ok(GeneratedInstance::ConversationPractice { content }) => html! {
            <narrative::ConversationPracticeView key={props.raw.clone()} content={content} on_scored={props.on_scored.clone()} />
        },
        Ok(GeneratedInstance::SentenceTransformation { .. }) => {
            html! { <p role="alert">{"Transformation content requires the transformation renderer."}</p> }
        }
        Ok(GeneratedInstance::Matching { .. }) => {
            html! { <p role="alert">{"Matching content must be opened with the Matching exercise renderer."}</p> }
        }
        Ok(GeneratedInstance::SentenceTranslation { sentence }) => html! {
            <translation::TranslationPractice
                key={format!("{}:{}", props.seed, props.raw)}
                sentence={sentence}
                seed={props.seed}
                show_pinyin={props.show_pinyin}
                highlight_boundary_words={props.highlight_boundary_words}
                play_source_audio={props.play_source_audio}
                on_scored={props.on_scored.clone()}
            />
        },
        Ok(GeneratedInstance::ImageVocabulary {
            choices,
            correct_ids,
            grid_size,
            image_url,
            scene,
        }) => html! {
            <image::ImagePractice
                key={props.raw.clone()}
                choices={choices}
                correct_ids={correct_ids}
                grid_size={grid_size}
                seed={props.seed}
                image_url={image_url}
                scene={scene}
                on_scored={props.on_scored.clone()}
                on_regenerate={props.on_regenerate.clone()}
            />
        },
    };
    html! { <section class="space-y-4">{body}</section> }
}
