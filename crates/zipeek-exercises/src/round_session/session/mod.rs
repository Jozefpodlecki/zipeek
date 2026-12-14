use super::{
    matching::{CardChoice, MatchAction, MatchKey, MatchQuestion, MatchState},
    mcq::{McqAction, McqKey, McqQuestion, McqState},
};
use std::rc::Rc;
use zipeek_core::{
    practice::{ExerciseVariant, FixedProgress, NormalizedPracticeQuery},
    round::RoundContent,
};
use crate::session::{ExerciseInstance, ExerciseResult, QuizSession};

mod reducer;
mod round;
mod types;

pub use round::ActiveRound;
pub use types::{SessionKey, SessionStats};

pub use reducer::{SessionAction, SessionState};
