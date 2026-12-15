use yew::prelude::*;
use zipeek_browser::audio::WaveformPeaks;

const VIEW_WIDTH: f32 = 320.0;
const VIEW_HEIGHT: f32 = 72.0;
const MAX_BAR_HEIGHT: f32 = 62.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WaveformActivity {
    #[default]
    Quiet,
    Active,
}

#[derive(Properties, PartialEq)]
pub struct AudioWaveformProps {
    pub peaks: WaveformPeaks,
    #[prop_or_default]
    pub activity: WaveformActivity,
}

#[function_component(AudioWaveform)]
pub fn audio_waveform(props: &AudioWaveformProps) -> Html {
    let levels = props.peaks.as_slice();
    let count = if levels.is_empty() { 40 } else { levels.len() };
    let stride = VIEW_WIDTH / count as f32;
    let bar_width = stride * 0.56;
    let active = props.activity == WaveformActivity::Active;
    html! {
        <svg
            data-component="audio-waveform"
            data-active={active.to_string()}
            viewBox="0 0 320 72"
            role="presentation"
            aria-hidden="true"
            class="h-16 w-full text-accent"
            preserveAspectRatio="xMidYMid meet"
        >
            {for (0..count).map(|index| {
                let level = levels.get(index).copied().unwrap_or(0.0);
                let height = 3.0 + level * (MAX_BAR_HEIGHT - 3.0);
                html! {
                    <rect
                        key={index}
                        x={(index as f32 * stride + (stride - bar_width) / 2.0).to_string()}
                        y={((VIEW_HEIGHT - height) / 2.0).to_string()}
                        width={bar_width.to_string()}
                        height={height.to_string()}
                        rx="2"
                        fill="currentColor"
                        opacity={if active { "1" } else { "0.6" }}
                    />
                }
            })}
        </svg>
    }
}
