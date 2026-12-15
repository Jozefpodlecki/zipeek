use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_games::icon_pairs::AudioCommand;

use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use zipeek_services::speech::{PlaybackTicket, SpeechError, SpeechService};
use zipeek_plugin_web::contexts::speech::use_speech_service;
use zipeek_application::notifications::SpeechNotification;

#[derive(Default)]
struct AudioState {
    generation: u64,
    ticket: Option<PlaybackTicket>,
}

impl AudioState {
    fn invalidate(&mut self, speech: &SpeechService) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        if let Some(ticket) = self.ticket.take() {
            speech.cancel_pronunciation(ticket);
        }
        self.generation
    }
}

#[hook]
pub fn use_icon_audio() -> Callback<AudioCommand> {
    let speech = use_speech_service();
    let notifications = use_notification_bus().speech;
    let active = use_mut_ref(AudioState::default);
    {
        let active = active.clone();
        use_effect_with(speech.clone(), move |speech| {
            let speech = speech.clone();
            move || {
                active.borrow_mut().invalidate(&speech);
            }
        });
    }
    Callback::from(move |command: AudioCommand| {
        let generation = active.borrow_mut().invalidate(&speech);
        let AudioCommand::Play { hanzi, reading } = command else {
            return;
        };
        let speech = speech.clone();
        let active = active.clone();
        let notifications = notifications.clone();
        spawn_local(async move {
            let prepared = speech.prepare_mandarin(&hanzi, Some(&reading)).await;
            if active.borrow().generation != generation {
                return;
            }
            let playback = match prepared.and_then(|prepared| speech.play_prepared(&prepared)) {
                Ok(playback) => playback,
                Err(error) => {
                    log::warn!("Icon Pairs pronunciation failed: {error}");
                    notifications.publish(SpeechNotification::Unavailable);
                    return;
                }
            };
            active.borrow_mut().ticket = Some(playback.ticket);
            let result = playback.completed().await;
            if active.borrow().generation != generation {
                return;
            }
            active.borrow_mut().ticket = None;
            if let Err(error) = result
                && !matches!(error, SpeechError::Cancelled)
            {
                log::warn!("Icon Pairs pronunciation failed: {error}");
                notifications.publish(SpeechNotification::Unavailable);
            }
        });
    })
}
