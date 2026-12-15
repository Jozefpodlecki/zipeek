use crate::practice::AuthoredOptions;
use zipeek_plugin_web::practice::feedback::ContinueExerciseKind;
use crate::settings::use_preferences_service;
use yew::prelude::*;
use zipeek_application::speech::PronunciationRequest;
use zipeek_exercises::speaking::PREVIEW_TARGETS;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;

use zipeek_plugin_web::practice::feedback::ContinueExercise;
use zipeek_plugin_web::practice::surface::ExerciseSurface;
use zipeek_plugin_web::practice::instruction::InstructionIcon;
use crate::speech::SpeakingRecorder;

#[derive(Properties, PartialEq)]
pub struct SpeakingPracticeProps {
    pub seed: u64,
    #[prop_or_default]
    pub options: AuthoredOptions,
    pub on_completed: Option<Callback<()>>,
}

#[function_component(Speaking)]
pub fn speaking() -> Html {
    html! {
        <SpeakingPractice
            seed={0}
            on_completed={None}
        />
    }
}

#[function_component(SpeakingPractice)]
pub fn speaking_practice(props: &SpeakingPracticeProps) -> Html {
    let typography = use_preferences_service().exercise_typography();
    let in_session = props.on_completed.is_some();
    let initial = props.seed as usize % PREVIEW_TARGETS.len();
    let selected = use_state(move || initial);
    let target = &PREVIEW_TARGETS[*selected];
    let instance = target
        .instance()
        .expect("validated built-in speaking target");
    let on_continue = {
        let completed = props.on_completed.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(completed) = &completed {
                completed.emit(());
            }
        })
    };

    let body = html! {
        <>
            <section
                data-component="speaking-target-selector"
                class="space-y-3"
                aria-label="Choose a pronunciation practice sentence"
            >
                <h2
                    class={Typography::Heading.class()}
                >
                    {"Choose a sentence"}
                </h2>
                <div
                    class={FlowStyle::WrappingRow.class()}
                >
                    {for PREVIEW_TARGETS.iter().enumerate().map(|(index, candidate)| {
                        let selected = selected.clone();
                        let current = *selected == index;
                        let on_select = Callback::from(move |_: MouseEvent| selected.set(index));
                        let element_classes_1 = classes!(
                                        "rounded-lg",
                                        "border",
                                        "px-4",
                                        "py-2",
                                        typography.tile(),
                                        "font-semibold",
                                        if current { "border-accent bg-accent-soft" } else { "border-line bg-surface" },
                                    );
                        html! {
                            <Button key={candidate.id} pressed={current.to_string()} class={element_classes_1} on_click={on_select} data={DataAttributes::default().with("data-action", "select-speaking-target")}>
                                <>{candidate.focus_word}</>
                            </Button>
                        }
                    })}
                </div>
            </section>
            <section
                data-component="speaking-target"
                data-exercise-definition={instance.definition_id}
                data-exercise-instance={instance.id}
                class="rounded-2xl border border-line bg-surface p-5 space-y-2"
            >
                <p
                    class="text-xs font-semibold uppercase tracking-wider text-muted"
                >
                    {"Read this sentence aloud"}
                </p>
                <p
                    lang="zh-Hans"
                    class={classes!("font-semibold", typography.prompt())}
                >
                    {target.sentence}
                </p>
                if props.options.speaking_pinyin { <p class="text-muted">{target.pinyin}</p> }
                if props.options.speaking_meaning { <p class={Typography::BodyMuted.class()}>{target.translation}</p> }
                <p
                    class={Typography::SmallHeading.class()}
                >
                    {if props.options.speaking_pinyin { format!("Focus: {} · {}", target.focus_word, target.focus_reading) } else { format!("Focus: {}", target.focus_word) }}
                </p>
            </section>
            <SpeakingRecorder
                key={target.id}
                target={PronunciationRequest::new(target.sentence, "zh-CN", Some(target.pinyin))}
            />
            <p
                class={Typography::BodyMuted.class()}
            >
                {"Changing the sentence discards the previous recording. Text verification is optional and unscored; it does not assess pronunciation, tones or proficiency."}
            </p>
            {
                if props.on_completed.is_some() {
                    html! {
                        <ContinueExercise
                            on_continue={on_continue}
                            label={Some(AttrValue::from("Continue without a score"))}
                            kind={ContinueExerciseKind::Speaking}
                        />
                    }
                } else {
                    Html::default()
                }
            }
        </>
    };
    html! {
        <section data-component="speaking-page" class="mx-auto w-full max-w-3xl">
            {if in_session {
                html! {
                    <ExerciseSurface icon={InstructionIcon::Speak} instruction="Read the sentence aloud, then listen to your recording.">
                        {body}
                    </ExerciseSurface>
                }
            } else {
                html! {
                    <div class="space-y-6 p-5">
                        <header class="space-y-2">
                            <h1 class={Typography::PageTitle.class()}>{"Pronunciation Practice"}</h1>
                            <p class="text-muted">{"Choose a Mandarin sentence, then record and replay your pronunciation in context."}</p>
                        </header>
                        {body}
                    </div>
                }
            }}
        </section>
    }
}
