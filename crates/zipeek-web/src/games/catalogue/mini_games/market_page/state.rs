use std::rc::Rc;
use yew::Reducible;
use zipeek_exercises::mini_games::market::{
    MarketAction, MarketDifficulty, MarketState, MarketSupport,
};

#[derive(Clone, Debug, PartialEq)]
pub struct MarketController {
    pub game: MarketState,
    pub playing: bool,
    pub difficulty: MarketDifficulty,
    pub support: MarketSupport,
    pub audio_error: Option<String>,
    pub setup_error: Option<String>,
}

impl Default for MarketController {
    fn default() -> Self {
        Self {
            game: MarketState::default(),
            playing: false,
            difficulty: MarketDifficulty::Easy,
            support: MarketSupport::Guided,
            audio_error: None,
            setup_error: None,
        }
    }
}

pub enum PageAction {
    Difficulty(MarketDifficulty),
    Support(MarketSupport),
    Start(u64),
    Setup,
    SetupError(String),
    AudioError(Option<String>),
    Game(MarketAction),
}

impl Reducible for MarketController {
    type Action = PageAction;

    fn reduce(self: Rc<Self>, action: PageAction) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            PageAction::Difficulty(value) => {
                next.difficulty = value;
                next.setup_error = None;
            }
            PageAction::Support(value) => {
                next.support = value;
                next.setup_error = None;
            }
            PageAction::Start(seed) => {
                next.game
                    .apply(MarketAction::NewGame(next.difficulty, next.support, seed));
                next.audio_error = None;
                next.setup_error = None;
                next.playing = true;
            }
            PageAction::Setup => {
                next.playing = false;
                next.audio_error = None;
            }
            PageAction::SetupError(error) => {
                next.playing = false;
                next.setup_error = Some(error);
            }
            PageAction::AudioError(error) => next.audio_error = error,
            PageAction::Game(action) => next.game.apply(action),
        }
        Rc::new(next)
    }
}
