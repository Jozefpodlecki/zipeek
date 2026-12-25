use yew_icons::{Icon, IconData};
use zipeek_exercises::ai_narrative::*;
use zipeek_pedagogy::learning::assessment::ExerciseAssessment;
use zipeek_ui::button::IconButton;
mod dialogue_response;
mod image;
mod narrative;
mod order;
mod phrase;
mod translation;

use crate::practice::generated::GeneratedInstance;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct GeneratedPracticeProps {
    pub raw: String,
    pub exercise_id: String,
    pub seed: u64,
    #[prop_or_default]
    pub contextual_image: Option<String>,
    #[prop_or(false)]
    pub show_pinyin: bool,
    #[prop_or_default]
    pub show_slots: bool,
    #[prop_or_default]
    pub narrative_settings: NarrativeSettings,
    #[prop_or(false)]
    pub highlight_boundary_words: bool,
    #[prop_or(false)]
    pub play_source_audio: bool,
    pub on_scored: Callback<bool>,
    pub on_assessed: Callback<ExerciseAssessment>,
    pub on_regenerate: Callback<MouseEvent>,
}

#[function_component(GeneratedPractice)]
pub fn generated_practice(props: &GeneratedPracticeProps) -> Html {
    let decoded = GeneratedInstance::decode(&props.raw, &props.exercise_id);
    let report = decoded.as_ref().ok().and_then(|instance| match instance {
        GeneratedInstance::StoryBuilder { content } => {
            content.validation_report(props.narrative_settings).ok()
        }
        GeneratedInstance::ReadingComprehension { content } => {
            content.validation_report(props.narrative_settings).ok()
        }
        GeneratedInstance::ConversationPractice { content } => {
            content.validation_report(props.narrative_settings).ok()
        }
        _ => None,
    });
    let body = match decoded {
        Err(error) => {
            if props.exercise_id == "image-vocabulary" {
                html! {
                    <div
                        role="alert"
                        class="mx-auto max-w-xl space-y-3 rounded-2xl border border-line bg-surface p-5"
                    >
                        <p>{format!("The saved picture exercise is invalid: {error}")}</p>
                        <IconButton
                            class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white"
                            title="Regenerate image"
                            label="Regenerate image"
                            on_click={props.on_regenerate.clone()}
                            icon={IconData::LUCIDE_REFRESH_CW}
                            width="20px"
                            height="20px"
                        />
                    </div>
                }
            } else {
                html! {
                    <p role="alert">
                        {format!("This generated exercise is invalid: {error}")}
                    </p>
                }
            }
        }
        Ok(GeneratedInstance::StoryBuilder { content }) => html! {
            <narrative::StoryPractice
                key={props.raw.clone()}
                content={content}
                pinyin={props.narrative_settings.story_pinyin}
                on_scored={props.on_scored.clone()}
            />
        },
        Ok(GeneratedInstance::ReadingComprehension { content }) => html! {
            <narrative::ReadingPractice
                key={props.raw.clone()}
                content={content}
                show_pinyin={props.narrative_settings.reading_pinyin}
                on_scored={props.on_scored.clone()}
            />
        },
        Ok(GeneratedInstance::DialogueResponse { content }) => html! {
            <dialogue_response::DialogueResponseView
                key={props.raw.clone()}
                content={content}
                show_pinyin={props.narrative_settings.conversation_pinyin}
                on_scored={props.on_scored.clone()}
            />
        },
        Ok(GeneratedInstance::ConversationPractice { content }) => html! {
            <narrative::ConversationPracticeView
                key={props.raw.clone()}
                content={content}
                show_pinyin={props.narrative_settings.conversation_pinyin}
                on_scored={props.on_scored.clone()}
            />
        },
        Ok(GeneratedInstance::SentenceBuilder { .. }) => html! {
            <p role="alert">{"Builder content requires the Sentence Builder renderer."}</p>
        },
        Ok(GeneratedInstance::SentenceTransformation { .. }) => {
            html! {
                <p role="alert">
                    {"Transformation content requires the transformation renderer."}
                </p>
            }
        }
        Ok(GeneratedInstance::PhraseBuilder { content }) => html! {
            <phrase::PhrasePractice
                key={format!("{}:{}", props.seed, props.raw)}
                content={content}
                seed={props.seed}
                on_assessed={props.on_assessed.clone()}
            />
        },
        Ok(GeneratedInstance::SentenceTranslation {
            sentence,
            contextual_scene,
        }) => html! {
            <translation::TranslationPractice
                key={format!("{}:{}", props.seed, props.raw)}
                sentence={sentence}
                contextual_scene={contextual_scene.is_some()}
                contextual_image={props.contextual_image.clone()}
                seed={props.seed}
                show_pinyin={props.show_pinyin}
                show_slots={props.show_slots}
                highlight_boundary_words={props.highlight_boundary_words}
                play_source_audio={props.play_source_audio}
                on_scored={props.on_scored.clone()}
            />
        },
        Ok(GeneratedInstance::ImageVocabulary {
            choices,
            correct_ids,
            grid_size,
            image,
            scene,
        }) => html! {
            <image::ImagePractice
                key={props.raw.clone()}
                choices={choices}
                correct_ids={correct_ids}
                grid_size={grid_size}
                seed={props.seed}
                image={image}
                scene={scene}
                on_scored={props.on_scored.clone()}
                on_regenerate={props.on_regenerate.clone()}
            />
        },
    };
    html! { <section class="space-y-4">
        if let Some(report) = report {
            if !report.warnings.is_empty() {
                <GenerationWarnings
                    key={props.raw.clone()}
                    warnings={report.warnings}
                />
            }
        }
        {body}
    </section> }
}

#[derive(Properties, PartialEq)]
struct GenerationWarningsProps {
    warnings: Vec<GenerationWarning>,
}

#[function_component(GenerationWarnings)]
fn generation_warnings(props: &GenerationWarningsProps) -> Html {
    let dismissed = use_state(|| false);
    let dismiss = {
        let dismissed = dismissed.clone();
        Callback::from(move |_: MouseEvent| dismissed.set(true))
    };
    if *dismissed {
        return Html::default();
    }
    html! {
        <aside
            class="flex items-start gap-2 rounded-lg border border-line bg-raised p-3 text-xs text-ink"
            role="status"
            data-practice-generation-warning=""
        >
            <Icon
                data={IconData::LUCIDE_INFO}
                width="16px"
                height="16px"
                class="shrink-0 text-accent"
            />
            <div class="min-w-0 flex-1 space-y-1">
                <p class="font-medium">{"Generation warning"}</p>
                {for props.warnings.iter().map(|warning| {
                    let message = match warning {
                        GenerationWarning::SentenceCount { requested, actual } => format!("Generated {actual} sentences; requested {requested}."),
                        GenerationWarning::GapCount { requested, actual } => format!("Created {actual} answerable gaps; requested {requested}."),
                        GenerationWarning::TurnCount { requested, actual } => format!("Generated {actual} turns; requested {requested}."),
                        GenerationWarning::PinyinUnavailable { actual } => format!("Pinyin unavailable for {actual} line(s)."),
                    };
                    html! { <p class="text-muted">{message}</p> }
                })}
            </div>
            <IconButton
                class="flex size-7 shrink-0 items-center justify-center rounded-md text-muted hover:bg-surface focus-visible:outline-2 focus-visible:outline-accent"
                title="Dismiss warning"
                label="Dismiss warning"
                on_click={dismiss}
                icon={IconData::LUCIDE_X}
                width="14px"
                height="14px"
            />
        </aside>
    }
}
