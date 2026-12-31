mod board;
mod layout;

use self::board::MatchingBoard;
use super::{audio::AudioPreparation, playback::use_quiz_playback, state::QuizInteractionState};
use yew::prelude::*;
use zipeek_exercises::local_quiz::QuizRound;

#[derive(Clone, Properties, PartialEq)]
pub struct MatchingProps {
    pub question: QuizRound,
    pub quiz_format: String,
    pub seed: u64,
    pub reverse_matching: bool,
    pub show_pinyin: bool,
    pub play_hanzi_audio: bool,
    pub interaction: UseReducerHandle<QuizInteractionState>,
    pub audio: AudioPreparation,
    pub on_pick_pair: Callback<i32>,
    pub on_pick_prompt: Callback<i32>,
    pub on_continue: Callback<MouseEvent>,
}

#[function_component(Matching)]
pub fn matching(props: &MatchingProps) -> Html {
    let playback = use_quiz_playback(props.question.clone());
    html! {
        <MatchingBoard
            matching={(*props).clone()}
            playback={playback.state}
            on_play={playback.play}
        />
    }
}
