use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;
mod board;
mod waveform;

use zipeek_ui::progress::LinearProgress;
use zipeek_ui::button::Button;
use self::board::MatchingBoard;
use super::{audio::AudioPreparation, state::QuizInteractionState};
use gloo::timers::callback::Interval;
use yew::prelude::*;
use zipeek_browser::local_speech;
use zipeek_exercises::local_quiz::QuizRound;

#[derive(Clone, Properties, PartialEq)]
pub struct MatchingProps {
    pub question: QuizRound,
    pub quiz_format: String,
    pub seed: u64,
    pub reverse_matching: bool,
    pub show_pinyin: bool,
    pub play_hanzi_audio: bool,
    pub interaction: UseReducerHandle<QuizInteractionState>,
    pub audio: AudioPreparation,
    pub on_pick_pair: Callback<i32>,
    pub on_pick_prompt: Callback<i32>,
    pub on_continue: Callback<MouseEvent>,
}

#[function_component(Matching)]
pub fn matching(props: &MatchingProps) -> Html {
    let question = &props.question;
    let active_audio = use_state(|| None::<i32>);
    let playback_progress = use_state_eq(|| 0.0_f64);
    {
        let playback_progress = playback_progress.clone();
        use_effect_with(*active_audio, move |active| {
            let interval = active.map(|_| {
                let playback_progress = playback_progress.clone();
                Interval::new(60, move || {
                    if let Some(fraction) = local_speech::playback_progress() {
                        let fraction = (fraction.clamp(0.0, 1.0) * 100.0).round() / 100.0;
                        playback_progress.set(fraction);
                    }
                })
            });
            move || drop(interval)
        });
    }
    let audio_mode = matches!(props.quiz_format.as_str(), "audio-hanzi" | "audio-meaning");
    let prepared_audio = props.audio.prepared_audio.clone();
    let audio_progress = props.audio.progress.clone();
    let audio_failed_word = props.audio.failed_word.clone();
    let audio_retry = props.audio.retry.clone();
    if audio_mode && prepared_audio.is_none() {
        html! {
            <div class="mx-auto flex w-full max-w-md flex-col items-center gap-5 py-6 text-center" data-audio-preparing="" aria-busy="true">
                <span class="loading-spinner" aria-hidden="true" />
                <div class="space-y-2">
                    <h2 class="text-lg font-semibold text-ink">{"Preparing..."}</h2>
                    <p role="status" aria-live="polite" class="sr-only" data-audio-preparation-progress="">
                        {format!("{} of {} audio prompts ready", *audio_progress, question.words.len())}
                    </p>
                </div>
                <LinearProgress class="h-1.5 w-full overflow-hidden rounded-full bg-raised" label="Audio preparation" maximum={question.words.len().to_string()} value={audio_progress.to_string()}>
                    <div class="h-full rounded-full bg-brand-action transition-[width] duration-300 motion-reduce:transition-none"
                        style={format!("width: {}%", *audio_progress * 100 / question.words.len().max(1))} />
                </LinearProgress>
            </div>
        }
    } else if audio_mode && prepared_audio.as_ref().is_some_and(Result::is_err) {
        let error = prepared_audio
            .as_ref()
            .and_then(|v| v.as_ref().err())
            .cloned()
            .unwrap_or_default();
        let on_retry = {
            let audio_retry = audio_retry.clone();
            Callback::from(move |_: MouseEvent| audio_retry.set(audio_retry.wrapping_add(1)))
        };
        let failed = (*audio_failed_word).clone();
        html! {
            <div class="mx-auto flex w-full max-w-lg flex-col gap-4 py-4" data-audio-preparation-failed="">
                <div class="space-y-1">
                    <h2 class="text-lg font-semibold text-ink">{"Audio could not be prepared"}</h2>
                    <p class={Typography::BodyMuted.class()} role="alert">{error}</p>
                    {if let Some((index, hanzi)) = failed {
                        html! { <p class="text-sm text-ink" data-audio-failed-word="">
                            {format!("Failed on word {index} of {}: {hanzi}", question.words.len())}
                        </p> }
                    } else { Html::default() }}
                </div>
                <div class="rounded-lg border border-line bg-raised/50 px-4 py-3">
                    <p class="mb-2 text-xs font-medium text-muted">{"Words selected for this round"}</p>
                    <div class={FlowStyle::WrappingRow.class()} data-audio-selected-words="">
                        {for question.words.iter().map(|word| html! {
                            <span key={word.id} lang="zh" class="rounded-md border border-line px-2.5 py-1 text-sm font-[family-name:var(--hanzi-font)] text-ink">{&word.hanzi}</span>
                        })}
                    </div>
                </div>
                <Button class="inline-flex min-h-11 w-fit items-center rounded-lg bg-brand-action px-5 py-2 text-sm font-semibold text-white hover:bg-brand-hover focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent" on_click={on_retry}>
                    {"Try again"}
                </Button>
            </div>
        }
    } else {
        html! { <MatchingBoard matching={(*props).clone()} active_audio={active_audio} playback_progress={playback_progress} /> }
    }
}
