mod gameplay;
mod generation;
mod model;
mod runtime;

use model::Answer;
pub use model::{
    Candidate, CharacterHunt, Difficulty, FoundWord, HuntError, HuntSessionStats, TapResult, Tile,
};
pub use runtime::{HintFeedback, HuntAction, HuntPhase, HuntState, IncorrectFeedback};

#[cfg(test)]
mod tests;
