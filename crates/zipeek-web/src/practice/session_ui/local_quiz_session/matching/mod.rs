mod board;

use self::board::MatchingBoard;
use super::{audio::AudioPreparation, state::QuizInteractionState};
use gloo::timers::callback::Interval;
use yew::prelude::*;
use zipeek_browser::local_speech;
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
    let active_audio = use_state(|| None::<i32>);
    let playback_progress = use_state_eq(|| 0.0_f64);
    {
        let playback_progress = playback_progress.clone();
        use_effect_with(*active_audio, move |active| {
            let interval = active.map(|_| {
                let playback_progress = playback_progress.clone();
                Interval::new(60, move || {
                    if let Some(fraction) = local_speech::playback_progress() {
                        let fraction = (fraction.clamp(0.0, 1.0) * 100.0).round() / 100.0;
                        playback_progress.set(fraction);
                    }
                })
            });
            move || drop(interval)
        });
    }
    html! { <MatchingBoard matching={(*props).clone()} active_audio={active_audio} playback_progress={playback_progress} /> }
}
