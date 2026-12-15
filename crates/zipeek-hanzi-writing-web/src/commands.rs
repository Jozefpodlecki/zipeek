use web_sys::MouseEvent;
use yew::prelude::*;
use zipeek_hanzi_writing::practice::WritingAction;

use super::controller::WritingState;

pub struct WritingCommands {
    pub replay: Callback<MouseEvent>,
    pub undo: Callback<MouseEvent>,
    pub clear: Callback<MouseEvent>,
    pub toggle_guide: Callback<MouseEvent>,
}

#[hook]
pub fn use_writing_commands(state: UseReducerHandle<WritingState>) -> WritingCommands {
    let replay = command(&state, || WritingAction::Replay);
    let undo = command(&state, || WritingAction::Undo);
    let clear = command(&state, || WritingAction::Clear);
    let toggle_guide = command(&state, || WritingAction::ToggleGuide);
    WritingCommands {
        replay,
        undo,
        clear,
        toggle_guide,
    }
}

fn command(
    state: &UseReducerHandle<WritingState>,
    action: impl Fn() -> WritingAction + 'static,
) -> Callback<MouseEvent> {
    let state = state.clone();
    Callback::from(move |_: MouseEvent| state.dispatch(action()))
}
