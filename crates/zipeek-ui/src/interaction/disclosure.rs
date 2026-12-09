use yew::prelude::*;

#[hook]
pub fn use_disclosure(initial: bool) -> UseStateHandle<bool> {
    use_state(move || initial)
}

pub fn toggle_disclosure(state: &UseStateHandle<bool>) -> Callback<MouseEvent> {
    let state = state.clone();
    Callback::from(move |_: MouseEvent| state.set(!*state))
}
