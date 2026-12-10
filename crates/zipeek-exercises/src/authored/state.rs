#[derive(Clone, Debug, Default, PartialEq)]
pub struct AuthoredState {
    pub input: String,
    pub checked: bool,
    pub composing: bool,
    pub played: bool,
    pub plays: u8,
    pub audio_error: String,
}

pub enum AuthoredAction {
    Reset,
    Edit(String),
    Composition(bool),
    Check { requires_playback: bool },
    PlaybackSucceeded,
    PlaybackFailed(String),
}

impl AuthoredState {
    pub fn can_check(&self, requires_playback: bool) -> bool {
        !self.checked
            && !self.composing
            && !self.input.trim().is_empty()
            && (!requires_playback || self.played)
    }

    pub fn playback_allowed(&self, replay_limit: u8) -> bool {
        replay_limit == 0 || self.plays < replay_limit
    }

    pub fn apply(&mut self, action: AuthoredAction) {
        match action {
            AuthoredAction::Reset => *self = Self::default(),
            AuthoredAction::Edit(value) if !self.checked => self.input = value,
            AuthoredAction::Composition(composing) => self.composing = composing,
            AuthoredAction::Check { requires_playback } if self.can_check(requires_playback) => {
                self.checked = true
            }
            AuthoredAction::PlaybackSucceeded => {
                self.played = true;
                self.plays = self.plays.saturating_add(1);
                self.audio_error.clear();
            }
            AuthoredAction::PlaybackFailed(message) => self.audio_error = message,
            _ => {}
        }
    }
}
