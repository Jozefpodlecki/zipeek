use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::speech::{
    AudioWaveform, PlaybackTicket, PreparedPronunciation, SpeechError, WaveformActivity,
    use_speech_service,
};

#[derive(Clone, PartialEq, Eq)]
enum PlaybackState {
    Idle,
    Playing,
    Failed,
}

#[derive(Properties, PartialEq)]
pub struct ListeningAudioProps {
    pub pronunciation: PreparedPronunciation,
    pub autoplay: bool,
}

#[function_component(ListeningAudio)]
pub fn listening_audio(props: &ListeningAudioProps) -> Html {
    let speech = use_speech_service();
    let state = use_state_eq(|| PlaybackState::Idle);
    let active = use_mut_ref(|| None::<PlaybackTicket>);
    let play = {
        let speech = speech.clone();
        let active = active.clone();
        let state = state.clone();
        let pronunciation = props.pronunciation.clone();
        Callback::from(move |()| {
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
        use_effect_with(
            (props.pronunciation.clone(), props.autoplay),
            move |(_, autoplay)| {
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
    let onclick = play.reform(|_: MouseEvent| ());
    let playing = *state == PlaybackState::Playing;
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
    html! {
        <div data-component="listening-audio" data-pronunciation-source={source} class="rounded-xl border border-line bg-raised px-4 py-5">
            <div class="flex min-h-16 items-center justify-center gap-4">
                <button
                    type="button"
                    class="grid size-14 shrink-0 place-items-center rounded-full bg-brand-action text-white hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-accent"
                    aria-label={label}
                    title={label}
                    data-listening-play=""
                    data-playing={playing.to_string()}
                    {onclick}
                >
                    <Icon data={icon} width="26" height="26" />
                </button>
                if let Some(peaks) = waveform {
                    <div class="min-w-0 flex-1">
                        <AudioWaveform peaks={peaks.clone()} activity={if playing { WaveformActivity::Active } else { WaveformActivity::Quiet }} />
                    </div>
                }
            </div>
            if *state == PlaybackState::Failed {
                <p role="alert" class="mt-2 text-center text-sm text-muted">{"Audio unavailable. Try playing again."}</p>
            }
        </div>
    }
}
