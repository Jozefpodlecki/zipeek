use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct PlaybackWaveformProps {
    pub peaks: Vec<f32>,
    pub progress: f64,
    pub duration_seconds: f64,
}

#[function_component(PlaybackWaveform)]
pub fn playback_waveform(props: &PlaybackWaveformProps) -> Html {
    html! {
        <span
            class="flex w-full items-center justify-center gap-3"
            aria-hidden="true"
            data-audio-playback-progress={format!("{:.2}", props.progress)}
        >
            <Icon
                data={IconData::LUCIDE_PLAY}
                width="18"
                height="18"
            />
            <span class="flex h-9 min-w-0 flex-1 items-center justify-center gap-[2px] overflow-hidden">
                {for props.peaks.iter().enumerate().map(|(index, peak)| {
                    let (height, played) = waveform_bar(*peak, index, props.peaks.len(), props.progress);
                    html! {
                        <span
                            key={index}
                            class={classes!("w-[3px]", "shrink", "min-w-0", "rounded-full", "transition-colors", "duration-75", "motion-reduce:transition-none", if played { "bg-brand-action" } else { "bg-brand-action/30" })}
                            style={format!("height: {height:.1}px")}
                        />
                    }
                })}
            </span>
            <span
                class="shrink-0 text-xs tabular-nums text-muted"
            >
                {format!("{:.1}s", props.duration_seconds)}
            </span>
        </span>
    }
}

fn waveform_bar(peak: f32, index: usize, count: usize, progress: f64) -> (f32, bool) {
    let height = 3.0 + peak.clamp(0.0, 1.0) * 23.0;
    let played = count > 0 && (index as f64 + 0.5) / count as f64 <= progress;
    (height, played)
}
