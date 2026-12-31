use super::state::HuntState;
use chrono::Utc;
use yew::prelude::*;
use zipeek_exercises::character_hunt::*;

#[derive(Clone, PartialEq)]
pub struct HuntSessionContext {
    session: UseReducerHandle<HuntState>,
    on_completed: Option<Callback<()>>,
}

impl HuntSessionContext {
    pub fn new(session: UseReducerHandle<HuntState>, on_completed: Option<Callback<()>>) -> Self {
        Self {
            session,
            on_completed,
        }
    }
    pub fn board(&self) -> Option<&CharacterHunt> {
        self.session.board()
    }
    pub fn difficulty(&self) -> Difficulty {
        self.session.difficulty
    }
    pub fn is_last_round(&self) -> bool {
        self.session.is_last_round()
    }
    pub fn hosted(&self) -> bool {
        self.on_completed.is_some()
    }
    pub fn consecutive_misses(&self) -> u32 {
        self.session.consecutive_misses
    }
    pub fn feedback(&self) -> &str {
        &self.session.feedback
    }
    pub fn hint_visible(&self) -> bool {
        self.session.hint.as_ref().is_some_and(|hint| hint.manual)
    }
    pub fn hint_order(&self, index: usize) -> Option<usize> {
        self.session
            .hint
            .as_ref()
            .and_then(|hint| hint.indices.iter().position(|tile| *tile == index))
            .map(|position| position + 1)
    }
    pub fn incorrect(&self, index: usize) -> bool {
        self.session
            .incorrect
            .as_ref()
            .is_some_and(|feedback| feedback.indices.contains(&index))
    }
    pub fn stats(&self) -> &HuntSessionStats {
        &self.session.stats
    }
    pub fn revealed_words(&self) -> u32 {
        self.session.revealed_words
    }
    pub fn select_tile(&self, index: usize) {
        self.session.dispatch(HuntAction::Tap(index));
    }
    pub fn request_hint(&self) {
        self.session.dispatch(HuntAction::ShowHint);
    }
    pub fn reveal_word(&self) {
        self.session.dispatch(HuntAction::RevealWord);
    }
    pub fn next_round(&self) {
        self.session
            .dispatch(HuntAction::NextRound(Utc::now().timestamp_millis() as u64));
    }
    pub fn continue_session(&self) {
        if self.board().is_some_and(CharacterHunt::complete) {
            if let Some(callback) = &self.on_completed {
                callback.emit(());
            }
        }
    }
}

#[hook]
pub fn use_hunt_session() -> HuntSessionContext {
    use_context::<HuntSessionContext>().expect("HuntSession must wrap Character Hunt consumers")
}
