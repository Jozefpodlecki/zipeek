use gloo::timers::callback::Interval;

use web_sys::Document;

use gloo::events::EventListener;
use gloo::timers::callback::Timeout;
use yew::prelude::*;

use super::game::CloudSession;
use zipeek_exercises::cloud_match::CloudAction;

#[hook]
pub fn use_cloud_lifecycle(document: Document, session: UseReducerHandle<CloudSession>) {
    {
        let document = document.clone();
        let session = session.clone();
        use_effect_with((), move |_| {
            let observed_document = document.clone();
            let listener = EventListener::new(&document, "visibilitychange", move |_| {
                if observed_document.hidden() {
                    session.dispatch(CloudAction::PauseWhenHidden);
                }
            });
            move || drop(listener)
        });
    }
    {
        let session = session.clone();
        let sequence = session.feedback_sequence;
        let has_feedback = !session.feedback.is_empty();
        use_effect_with((sequence, has_feedback), move |(sequence, visible)| {
            let timeout = if *visible {
                let session = session.clone();
                let sequence = *sequence;
                Some(Timeout::new(850, move || {
                    session.dispatch(CloudAction::ClearFeedback(sequence));
                }))
            } else {
                None
            };
            move || drop(timeout)
        });
    }
    let playing = session
        .game
        .as_ref()
        .is_some_and(|game| !game.finished && !game.paused);
    {
        let session = session.clone();
        use_effect_with(playing, move |running| {
            let interval = if *running {
                Some(Interval::new(1000, move || {
                    session.dispatch(CloudAction::Tick);
                }))
            } else {
                None
            };
            move || drop(interval)
        });
    }
}
