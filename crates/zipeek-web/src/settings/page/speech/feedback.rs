use zipeek_services::speech::SpeechError;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::feedback::*;
use zipeek_ui::typography::Typography;

fn microphone_percentage(level: f32) -> u32 {
    (level.clamp(0.0, 1.0) * 100.0).round() as u32
}

pub fn microphone_meter(level: f32) -> Html {
    let level = level.clamp(0.0, 1.0);
    let heights = [0.48, 0.72, 0.90, 0.60, 1.0, 0.68, 0.84, 0.54, 0.76];
    html! {
        <div
            data-speech-live-level=""
            role="meter"
            aria-label="Microphone input level"
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow={microphone_percentage(level).to_string()}
            class="flex h-9 items-center gap-1.5"
        >
            {for heights.iter().enumerate().map(|(index, factor)| {
                let height = (4.0 + level * *factor * 28.0).round();
                html! {
                    <span
                        key={index}
                        class="w-1 rounded-full bg-brand-action motion-safe:transition-[height] motion-safe:duration-75"
                        style={format!("height:{height}px")}
                    />
                }
            })}
        </div>
    }
}

pub fn speech_feedback(result: &Result<String, SpeechError>) -> Html {
    match result {
        Ok(value) => html! {
            <div
                class="flex items-start gap-2 text-sm text-foreground"
                role="status"
            >
                <Icon
                    data={IconData::LUCIDE_CHECK}
                    width="16px"
                    height="16px"
                />
                <span>
                    <span class="text-muted">
                        {"Heard: "}
                    </span>
                    <span
                        lang="zh-CN"
                        class={Typography::Heading.class()}
                    >
                        {value}
                    </span>
                </span>
            </div>
        },
        Err(error) => speech_error(error),
    }
}

pub fn speech_error(error: &SpeechError) -> Html {
    html! { <StatusNotice kind={StatusKind::Error} message={error.to_string()}/> }
}

pub fn speech_activity() -> Html {
    html! {
        <span
            class="inline-flex h-5 items-center gap-1"
            aria-hidden="true"
        >
            <span class="h-2 w-1 rounded-full bg-current animate-pulse motion-reduce:animate-none" />
            <span class="h-4 w-1 rounded-full bg-current animate-pulse [animation-delay:120ms] motion-reduce:animate-none" />
            <span class="h-5 w-1 rounded-full bg-current animate-pulse [animation-delay:240ms] motion-reduce:animate-none" />
            <span class="h-4 w-1 rounded-full bg-current animate-pulse [animation-delay:360ms] motion-reduce:animate-none" />
            <span class="h-2 w-1 rounded-full bg-current animate-pulse [animation-delay:480ms] motion-reduce:animate-none" />
        </span>
    }
}
