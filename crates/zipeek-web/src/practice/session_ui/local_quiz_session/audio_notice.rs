use super::audio::AudioPreparation;
use yew::prelude::*;
use zipeek_exercises::local_quiz::QuizRound;
use zipeek_ui::feedback::*;
use zipeek_ui::{button::*, layout::FlowStyle, progress::LinearProgress, typography::Typography};

#[derive(Properties, PartialEq)]
pub struct AudioNoticeProps {
    pub question: QuizRound,
    pub audio: AudioPreparation,
}

#[function_component(AudioNotice)]
pub fn audio_notice(props: &AudioNoticeProps) -> Html {
    let question = &props.question;
    let audio_mode = question.format.needs_audio();
    let prepared_audio = props.audio.prepared_audio.clone();
    let audio_progress = props.audio.progress.clone();
    let audio_failed_word = props.audio.failed_word.clone();
    let audio_retry = props.audio.retry.clone();
    if audio_mode && prepared_audio.is_none() {
        html! {
            <div
                class="mx-auto flex w-full max-w-md flex-col items-center gap-5 py-6 text-center"
                data-audio-preparing=""
                aria-busy="true"
            >
                <LoadingState
                    label="Preparing audio"
                    size={SpinnerSize::Compact}
                />
                <div class="space-y-2">
                    <h2 class="text-lg font-semibold text-ink">{"Preparing..."}</h2>
                    <p
                        role="status"
                        aria-live="polite"
                        class="sr-only"
                        data-audio-preparation-progress=""
                    >
                        {format!("{} of {} audio prompts ready", audio_progress, question.audio_words().len())}
                    </p>
                </div>
                <LinearProgress
                    class="h-1.5 w-full overflow-hidden rounded-full bg-raised"
                    label="Audio preparation"
                    maximum={question.audio_words().len().to_string()}
                    value={audio_progress.to_string()}
                >
                    <div
                        class="h-full rounded-full bg-brand-action transition-[width] duration-300 motion-reduce:transition-none"
                        style={format!("width: {}%", audio_progress * 100 / question.audio_words().len().max(1))}
                    />
                </LinearProgress>
            </div>
        }
    } else if audio_mode && prepared_audio.as_ref().is_some_and(Result::is_err) {
        let error = prepared_audio
            .as_ref()
            .and_then(|v| v.as_ref().err())
            .cloned()
            .unwrap_or_default();
        let on_retry = audio_retry;
        let failed = audio_failed_word.clone();
        html! {
            <div
                class="mx-auto flex w-full max-w-lg flex-col gap-4 py-4"
                data-audio-preparation-failed=""
            >
                <div class="space-y-1">
                    <h2 class="text-lg font-semibold text-ink">{"Audio could not be prepared"}</h2>
                    <p
                        class={Typography::BodyMuted.class()}
                        role="alert"
                    >{error}</p>
                    {if let Some((index, hanzi)) = failed.filter(|_| !question.format.is_mcq()) {
                        html! { <p class="text-sm text-ink" data-audio-failed-word="">
                            {format!("Failed on word {index} of {}: {hanzi}", question.audio_words().len())}
                        </p> }
                    } else { Html::default() }}
                </div>
                if !question.format.is_mcq() {
                <div class="rounded-lg border border-line bg-raised/50 px-4 py-3">
                    <p class="mb-2 text-xs font-medium text-muted">{"Words selected for this round"}</p>
                    <div
                        class={FlowStyle::WrappingRow.class()}
                        data-audio-selected-words=""
                    >
                        {for question.audio_words().into_iter().map(|word| html! {
                            <span
                                key={word.id}
                                lang="zh"
                                class="rounded-md border border-line px-2.5 py-1 text-sm font-[family-name:var(--hanzi-font)] text-ink"
                            >{&word.hanzi}</span>
                        })}
                    </div>
                </div>
                }
                <Button
                    variant={ButtonVariant::Primary}
                    class="min-h-11 w-fit px-5 py-2"
                    on_click={on_retry}
                >
                    {"Try again"}
                </Button>
            </div>
        }
    } else {
        Html::default()
    }
}
