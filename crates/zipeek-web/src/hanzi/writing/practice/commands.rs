use zipeek_hanzi_writing::practice::WritingAction;
use web_sys::MouseEvent;
use yew::prelude::*;

use super::{
    controller::WritingState,
    targets::TARGETS,
};

pub struct WritingCommands {
    pub replay: Callback<MouseEvent>,
    pub undo: Callback<MouseEvent>,
    pub clear: Callback<MouseEvent>,
    pub toggle_guide: Callback<MouseEvent>,
    pub next_character: Callback<MouseEvent>,
    pub select_target: Callback<usize>,
}

#[hook]
pub fn use_writing_commands(state: UseReducerHandle<WritingState>) -> WritingCommands {
    let replay = command(&state, || WritingAction::Replay);
    let undo = command(&state, || WritingAction::Undo);
    let clear = command(&state, || WritingAction::Clear);
    let toggle_guide = command(&state, || WritingAction::ToggleGuide);
    let next_character = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| {
            let target = (state.target + 1) % TARGETS.len();
            state.dispatch(WritingAction::Select {
                target,
                character: TARGETS[target].0.to_owned(),
            });
        })
    };
    let select_target = Callback::from(move |index: usize| {
        if let Some((character, _, _)) = TARGETS.get(index) {
            state.dispatch(WritingAction::Select {
                target: index,
                character: (*character).to_owned(),
            });
        }
    });

    WritingCommands {
        replay,
        undo,
        clear,
        toggle_guide,
        next_character,
        select_target,
    }
}

fn command(
    state: &UseReducerHandle<WritingState>,
    action: impl Fn() -> WritingAction + 'static,
) -> Callback<MouseEvent> {
    let state = state.clone();
    Callback::from(move |_: MouseEvent| state.dispatch(action()))
}
