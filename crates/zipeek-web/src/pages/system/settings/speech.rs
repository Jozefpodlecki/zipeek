use super::speech_controller::SpeechSettingsController;
use super::speech_controller::use_speech_settings_controller;

use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::speech_controller::{RecordingPhase, VOICE_SAMPLE};
use zipeek_browser::local_speech;

fn microphone_percentage(level: f32) -> u32 {
    (level.clamp(0.0, 1.0) * 100.0).round() as u32
}

fn microphone_meter(level: f32) -> Html {
    let level = level.clamp(0.0, 1.0);
    let heights = [0.48, 0.72, 0.90, 0.60, 1.0, 0.68, 0.84, 0.54, 0.76];
    html! {
        <div data-speech-live-level="" role="meter" aria-label="Microphone input level" aria-valuemin="0" aria-valuemax="100" aria-valuenow={microphone_percentage(level).to_string()} class="flex h-9 items-center gap-1.5">
            {for heights.iter().enumerate().map(|(index, factor)| {
                let height = (4.0 + level * *factor * 28.0).round();
                html! {
                    <span key={index} class="w-1 rounded-full bg-brand-action motion-safe:transition-[height] motion-safe:duration-75" style={format!("height:{height}px")} />
                }
            })}
        </div>
    }
}

fn speech_feedback(result: &Result<String, String>, transcript: bool) -> Html {
    match result {
        Ok(value) if transcript => html! {
            <div class="flex items-start gap-2 text-sm text-foreground" role="status">
                <Icon data={IconData::LUCIDE_CHECK} width="16px" height="16px" />
                <span><span class="text-muted">{"Heard: "}</span><span lang="zh-CN" class="font-semibold">{value}</span></span>
            </div>
        },
        Ok(_) => Html::default(),
        Err(message) => html! {
            <div class="flex items-start gap-2 text-sm text-red-300" role="alert">
                <span class="shrink-0"><Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="16px" height="16px" /></span>
                <span>{message}</span>
            </div>
        },
    }
}

fn speech_activity() -> Html {
    html! {
        <span class="inline-flex h-5 items-center gap-1" aria-hidden="true">
            <span class="h-2 w-1 rounded-full bg-current animate-pulse motion-reduce:animate-none" />
            <span class="h-4 w-1 rounded-full bg-current animate-pulse [animation-delay:120ms] motion-reduce:animate-none" />
            <span class="h-5 w-1 rounded-full bg-current animate-pulse [animation-delay:240ms] motion-reduce:animate-none" />
            <span class="h-4 w-1 rounded-full bg-current animate-pulse [animation-delay:360ms] motion-reduce:animate-none" />
            <span class="h-2 w-1 rounded-full bg-current animate-pulse [animation-delay:480ms] motion-reduce:animate-none" />
        </span>
    }
}

#[cfg(test)]
mod meter_tests {
    use super::microphone_percentage;

    #[test]
    fn meter_clamps_out_of_range_levels() {
        assert_eq!(microphone_percentage(-0.2), 0);
        assert_eq!(microphone_percentage(0.425), 43);
        assert_eq!(microphone_percentage(1.7), 100);
    }
}

#[function_component(SpeechSettings)]
pub(super) fn speech_settings() -> Html {
    let SpeechSettingsController {
        local,
        tts_feedback,
        stt_feedback,
        capabilities,
        listening,
        recording_phase,
        microphone_level,
        playing,
        on_select_browser,
        on_select_local,
        on_tts_test,
        on_stop_recording,
        on_stt_test,
        on_cancel,
    } = use_speech_settings_controller();
    html! {
        <section data-settings-speech="" class="rounded-2xl border border-line bg-surface p-5 shadow-sm sm:p-8 space-y-6">
            <div class="space-y-2">
                <h2 class="text-xl font-semibold">{"Mandarin speech"}</h2>
            </div>
            <fieldset class="space-y-3" aria-label="Microphone provider">
                <legend class="mb-2 font-semibold">{"Provider"}</legend>
                <div role="group" aria-label="Microphone provider" class="grid gap-3 sm:grid-cols-2">
                    <button type="button" data-speech-provider="browser"
                        aria-pressed={(!*local).to_string()}
                        onclick={on_select_browser}
                        class={classes!("min-h-20", "rounded-xl", "border-2", "p-4", "text-left", "transition-colors", "motion-reduce:transition-none", "focus-visible:outline", "focus-visible:outline-2", "focus-visible:outline-accent", if !*local {"border-brand-action bg-accent-soft"} else {"border-line bg-surface hover:bg-raised"})}>
                        <span class="block font-semibold">{"Browser microphone"}</span>
                        <span class="block text-sm text-muted">{"Browser recognition may use a cloud service. Pronunciation automatically prefers trusted local synthesis when available."}</span>
                    </button>
                    <button type="button" data-speech-provider="local"
                        aria-pressed={(*local).to_string()}
                        disabled={!local_speech::allowed()}
                        onclick={on_select_local}
                        class={classes!("min-h-20", "rounded-xl", "border-2", "p-4", "text-left", "transition-colors", "motion-reduce:transition-none", "focus-visible:outline", "focus-visible:outline-2", "focus-visible:outline-accent", "disabled:cursor-not-allowed", "disabled:opacity-40", if *local {"border-brand-action bg-accent-soft"} else {"border-line bg-surface hover:bg-raised"})}>
                        <span class="block font-semibold">{"Local Mandarin microphone"}</span>
                        <span class="block text-sm text-muted">{"Use local Qwen3-ASR for microphone recognition. Pronunciation automatically selects local TTS first."}</span>
                    </button>
                </div>
                if !local_speech::allowed() { <p class="text-sm text-muted">{"Local speech is available only from the trusted localhost:1420 development app."}</p> }
                if let Some(Err(message)) = &*capabilities {
                    <p class="text-sm text-red-300" role="alert">{message}</p>
                }
            </fieldset>
            <div class="grid items-stretch gap-5 md:grid-cols-2">
                <div class="flex min-w-0 flex-col gap-4 rounded-xl border border-line p-4 sm:p-5">
                    <h3 class="font-semibold">{"Listen to a phrase"}</h3>
                    <p class="text-lg font-medium" lang="zh-CN">{VOICE_SAMPLE}</p>
                    <div class="mt-auto flex items-center gap-3">
                        <button type="button" data-speech-test-tts="" onclick={if *local && *playing {on_cancel.clone()} else {on_tts_test.clone()}} disabled={*playing && !*local} class="inline-flex min-h-11 items-center justify-center gap-2 rounded-lg bg-brand-action px-4 font-semibold text-white transition-colors hover:brightness-110 disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transition-none">
                            <Icon data={if *playing {IconData::LUCIDE_SQUARE} else {IconData::LUCIDE_VOLUME_2}} width="18px" height="18px" />
                            <span>{if *playing {"Stop"} else {"Play sample"}}</span>
                        </button>
                        if *playing { {speech_activity()} }
                    </div>
                    <div data-speech-tts-status="" class="min-h-5" aria-live="polite">
                        if let Some(result) = &*tts_feedback {
                            {speech_feedback(result, false)}
                        }
                    </div>
                </div>
                <div class="flex min-w-0 flex-col gap-4 rounded-xl border border-line p-4 sm:p-5">
                    <h3 class="font-semibold">{"Speak Mandarin"}</h3>
                    <p class="text-sm text-muted">{"Speak a short Mandarin phrase."}</p>
                    <div class="mt-auto flex min-h-11 flex-wrap items-center gap-3">
                        <button type="button" data-speech-test-stt="" onclick={if *local && *recording_phase == RecordingPhase::Recording {on_stop_recording.clone()} else {on_stt_test.clone()}} disabled={*listening && (!*local || *recording_phase == RecordingPhase::Processing)} class="inline-flex min-h-11 items-center justify-center gap-2 rounded-lg bg-brand-action px-4 font-semibold text-white transition-colors hover:brightness-110 disabled:cursor-wait disabled:opacity-60 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent motion-reduce:transition-none">
                            <Icon data={if *recording_phase == RecordingPhase::Recording {IconData::LUCIDE_SQUARE} else {IconData::LUCIDE_MIC}} width="18px" height="18px" />
                            <span>{if *recording_phase == RecordingPhase::Recording {"Stop recording"} else if *recording_phase == RecordingPhase::Processing {"Recognizing..."} else if *listening {"Listening..."} else {"Start speaking"}}</span>
                        </button>
                        if *recording_phase == RecordingPhase::Recording && *local {
                            {microphone_meter(*microphone_level)}
                            <span class="sr-only" role="status">{"Microphone recording in progress"}</span>
                        }
                        if *listening && !*local { {speech_activity()} }
                    </div>
                    <div data-speech-stt-status="" class="min-h-10" aria-live="polite">
                        if *recording_phase == RecordingPhase::Processing {
                            <div class="flex items-center gap-2 text-sm text-muted" role="status">
                                <span class="h-3 w-3 animate-spin rounded-full border-2 border-current border-r-transparent motion-reduce:animate-none" aria-hidden="true" />
                                {"Transcribing your speech..."}
                            </div>
                        } else if let Some(result) = &*stt_feedback {
                            {speech_feedback(result, true)}
                        }
                    </div>
                </div>
            </div>
        </section>
    }
}
