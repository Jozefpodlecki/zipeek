use chrono::Utc;
use yew::prelude::*;
use zipeek_exercises::time_weaver::TimeWeaver;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DragSource {
    Bank(usize),
    Answer(usize),
}

pub fn random_session(question_count: usize) -> TimeWeaver {
    let mut bytes = [0u8; 8];
    if let Err(error) = getrandom::fill(&mut bytes) {
        log::warn!("Unable to obtain random seed for Time Weaver: {error}");
        return TimeWeaver::with_seed_and_count(
            Utc::now().timestamp_millis() as u64,
            question_count,
        );
    }
    TimeWeaver::with_seed_and_count(u64::from_le_bytes(bytes), question_count)
}

pub fn start_session(
    game: &UseStateHandle<TimeWeaver>,
    dragging: &UseStateHandle<Option<DragSource>>,
    audio_error: &UseStateHandle<bool>,
    started: &UseStateHandle<bool>,
    question_count: usize,
    begin: bool,
) {
    game.set(random_session(question_count));
    dragging.set(None);
    audio_error.set(false);
    started.set(begin);
}
