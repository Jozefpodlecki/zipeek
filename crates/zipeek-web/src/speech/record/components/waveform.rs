use gloo::timers::callback::Interval;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::local_speech::*;
use zipeek_ui::button::Button;

#[derive(Properties, PartialEq)]
pub struct WaveformProps {
    pub peaks: Vec<f32>,
    pub label: AttrValue,
    #[prop_or_default]
    pub progress: f64,
    #[prop_or_default]
    pub on_seek: Option<Callback<f64>>,
    #[prop_or_default]
    pub on_activate: Option<Callback<MouseEvent>>,
}

fn progress_bucket(value: f64) -> Option<f64> {
    value
        .is_finite()
        .then(|| (value.clamp(0.0, 1.0) * 100.0).round() / 100.0)
}

#[hook]
pub fn use_playback_progress(playback: Option<SpeechPlayback>) -> f64 {
    let progress = use_state_eq(|| None::<(SpeechPlayback, f64)>);
    {
        let progress = progress.clone();
        use_effect_with(playback, move |playback| {
            progress.set(None);
            let interval = playback.map(|handle| {
                let progress = progress.clone();
                Interval::new(60, move || {
                    let value = match handle.status() {
                        SpeechPlaybackStatus::Playing(value) => progress_bucket(value),
                        SpeechPlaybackStatus::Finished => Some(1.0),
                        SpeechPlaybackStatus::Waiting | SpeechPlaybackStatus::Interrupted => None,
                    };
                    progress.set(value.map(|value| (handle, value)));
                })
            });
            move || drop(interval)
        });
    }
    progress
        .as_ref()
        .filter(|(handle, _)| Some(*handle) == playback)
        .map(|(_, value)| *value)
        .unwrap_or_default()
}

#[function_component(Waveform)]
pub fn waveform(props: &WaveformProps) -> Html {
    let progress = props.progress.clamp(0.0, 1.0);
    let on_seek = props.on_seek.as_ref().map(|seek| {
        let seek = seek.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(target) = event
                .target()
                .and_then(|target| target.dyn_into::<HtmlInputElement>().ok())
            {
                if let Ok(value) = target.value().parse::<f64>() {
                    seek.emit((value / 1000.0).clamp(0.0, 1.0));
                }
            }
        })
    });
    html! {
        <div
            class="group relative flex h-10 min-w-0 items-center justify-center"
            role="group"
            aria-label={props.label.clone()}
        >
            <div
                class="flex w-full items-center justify-center gap-0.5 overflow-hidden"
                aria-hidden="true"
            >
                {for props.peaks.iter().enumerate().map(|(index, peak)| {
                    let height = 3.0 + peak.clamp(0.0, 1.0) * 34.0;
                    let played = (index as f64 + 0.5) / props.peaks.len().max(1) as f64;
                    let color = if played <= progress {
                        "bg-violet-300"
                    } else {
                        "bg-brand-action/45"
                    };
                    let class = classes!("min-w-0", "w-1", "rounded-full", "transition-colors", color);
                    html! {
                        <span
                            key={index}
                            {class}
                            style={format!("height:{height:.1}px")}
                        />
                    }
                })}
            </div>
            if let Some(on_activate) = props.on_activate.as_ref() {
                <Button
                    on_click={on_activate.clone()}
                    label={format!("Play {}", props.label)}
                    title="Play audio"
                    class="absolute inset-0 flex h-full w-full cursor-theme-pointer items-center justify-center rounded-lg text-sm font-medium text-muted focus-visible:outline focus-visible:outline-2 focus-visible:outline-violet-300"
                >
                    {if props.peaks.is_empty() {
                        html! {
                            <span class="text-xs">
                                {"Play reference"}
                            </span>
                        }
                    } else {
                        html! {
                            <span
                                class="rounded-full bg-surface/75 p-2 opacity-40 transition-opacity group-hover:opacity-100 group-focus-within:opacity-100"
                                aria-hidden="true"
                            >
                                <Icon
                                    data={IconData::LUCIDE_PLAY}
                                    width="17px"
                                    height="17px"
                                />
                            </span>
                        }
                    }}
                </Button>
            }
            if let Some(on_seek) = on_seek {
                if !props.peaks.is_empty() {
                    <input
                        type="range"
                        min="0"
                        max="1000"
                        step="1"
                        value={(progress * 1000.0).round().to_string()}
                        oninput={on_seek}
                        aria-label={format!("Seek {}", props.label)}
                        class="absolute inset-0 h-full w-full cursor-theme-pointer opacity-0 focus-visible:opacity-30"
                    />
                }
            }
        </div>
    }
}
