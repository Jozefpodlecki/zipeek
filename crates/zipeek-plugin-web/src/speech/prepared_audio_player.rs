use super::audio_menu::*;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::overlay::*;

use crate::contexts::speech::use_speech_service;
use super::audio_waveform::*;
use zipeek_services::speech::*;

#[derive(Clone, PartialEq, Eq)]
enum PlaybackState {
    Idle,
    Playing,
    Failed,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum PreparedAudioLayout {
    #[default]
    Panel,
    Compact,
}

#[derive(Properties, PartialEq)]
pub struct PreparedAudioPlayerProps {
    pub pronunciation: PreparedPronunciation,
    pub autoplay: bool,
    #[prop_or_default]
    pub suspended: bool,
    #[prop_or_default]
    pub layout: PreparedAudioLayout,
    #[prop_or_default]
    pub on_playback_change: Callback<bool>,
}

#[function_component(PreparedAudioPlayer)]
pub fn prepared_audio_player(props: &PreparedAudioPlayerProps) -> Html {
    let speech = use_speech_service();
    let anchor = use_node_ref();
    let state = use_state_eq(|| PlaybackState::Idle);
    let active = use_mut_ref(|| None::<PlaybackTicket>);
    let play = {
        let speech = speech.clone();
        let active = active.clone();
        let state = state.clone();
        let pronunciation = props.pronunciation.clone();
        let suspended = props.suspended;
        Callback::from(move |()| {
            if suspended {
                return;
            }
            if let Some(ticket) = active.borrow_mut().take() {
                speech.cancel_pronunciation(ticket);
                state.set(PlaybackState::Idle);
                return;
            }
            match speech.play_prepared(&pronunciation) {
                Ok(playback) => {
                    let ticket = playback.ticket;
                    *active.borrow_mut() = Some(ticket);
                    state.set(PlaybackState::Playing);
                    let active = active.clone();
                    let state = state.clone();
                    spawn_local(async move {
                        let result = playback.completed().await;
                        if *active.borrow() != Some(ticket) {
                            return;
                        }
                        active.borrow_mut().take();
                        match result {
                            Ok(()) | Err(SpeechError::Cancelled) => state.set(PlaybackState::Idle),
                            Err(error) => {
                                log::warn!("Listening audio failed: {error}");
                                state.set(PlaybackState::Failed);
                            }
                        }
                    });
                }
                Err(error) => {
                    log::warn!("Listening audio unavailable: {error}");
                    state.set(PlaybackState::Failed);
                }
            }
        })
    };
    {
        let active = active.clone();
        let speech = speech.clone();
        let play = play.clone();
        let state = state.clone();
        use_effect_with(
            (props.pronunciation.clone(), props.autoplay),
            move |(_, autoplay)| {
                state.set(PlaybackState::Idle);
                if *autoplay {
                    play.emit(());
                }
                move || {
                    if let Some(ticket) = active.borrow_mut().take() {
                        speech.cancel_pronunciation(ticket);
                    }
                }
            },
        );
    }
    {
        let active = active.clone();
        let speech = speech.clone();
        let state = state.clone();
        use_effect_with(props.suspended, move |suspended| {
            if *suspended {
                if let Some(ticket) = active.borrow_mut().take() {
                    speech.cancel_pronunciation(ticket);
                }
                state.set(PlaybackState::Idle);
            }
        });
    }
    let onclick = play.clone().reform(|_: MouseEvent| ());
    let playing = *state == PlaybackState::Playing;
    {
        let on_playback_change = props.on_playback_change.clone();
        use_effect_with(playing, move |playing| on_playback_change.emit(*playing));
    }
    let waveform = props.pronunciation.waveform();
    let source = props
        .pronunciation
        .source()
        .map(|source| source.as_str())
        .unwrap_or("silent");
    let label = if playing {
        "Stop audio"
    } else {
        "Play Mandarin pronunciation"
    };
    let icon = if playing {
        IconData::LUCIDE_SQUARE
    } else if waveform.is_some() {
        IconData::LUCIDE_PLAY
    } else {
        IconData::LUCIDE_VOLUME_2
    };
    let compact = props.layout == PreparedAudioLayout::Compact;
    let download = use_download_item(DownloadTarget::Prepared(props.pronunciation.clone()));
    let (menu_label, menu_icon) = if playing {
        ("Stop audio", IconData::LUCIDE_SQUARE)
    } else {
        ("Play audio", IconData::LUCIDE_PLAY)
    };
    let items = vec![ContextMenuItem::new(menu_label, menu_icon, play), download];
    html! {
        <div
            data-component="listening-audio"
            data-pronunciation-source={source}
            class={if compact { "shrink-0" } else { "rounded-xl border border-line bg-raised px-4 py-5" }}
        >
            <div class={if compact { "flex items-center" } else { "flex min-h-16 items-center justify-center gap-4" }}>
                <IconButton
                    variant={if compact { ButtonVariant::CompactIconOutline } else { ButtonVariant::Existing }}
                    class={if compact { "" } else { "grid size-14 shrink-0 place-items-center rounded-full bg-brand-action text-white hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent" }}
                    label={label}
                    title={label}
                    node_ref={anchor.clone()}
                    disabled={props.suspended}
                    on_click={onclick}
                    data={DataAttributes::default().with("data-listening-play", "").with("data-playing", playing.to_string())}
                    icon={icon}
                    width={if compact { "18" } else { "26" }}
                    height={if compact { "18" } else { "26" }}
                />
                <ContextMenu
                    {anchor}
                    label="Pronunciation actions"
                    {items}
                />
                if !compact {
                    if let Some(peaks) = waveform {
                        <div class="min-w-0 flex-1">
                            <AudioWaveform
                                peaks={peaks.clone()}
                                activity={if playing { WaveformActivity::Active } else { WaveformActivity::Quiet }}
                            />
                        </div>
                    }
                }
            </div>
            if *state == PlaybackState::Failed {
                <p
                    role="alert"
                    class="mt-2 text-center text-sm text-muted"
                >{"Audio unavailable. Try playing again."}</p>
            }
        </div>
    }
}
