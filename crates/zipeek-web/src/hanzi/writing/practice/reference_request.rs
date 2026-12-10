use zipeek_hanzi_writing::practice::WritingAction;
use std::{cell::Cell, rc::Rc};
use zipeek_pedagogy::writing::{PrefillAmount, WritingMode};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::hanzi::HanziRepository;

use super::controller::WritingState;
use super::stroke_loading::load;

#[hook]
pub fn use_reference_request(
    state: UseReducerHandle<WritingState>,
    queries: HanziRepository,
    character: String,
    selected_target: Option<usize>,
    retry: u64,
    mode: WritingMode,
    prefill: PrefillAmount,
    seed: u64,
) {
    let sequence = use_mut_ref(|| 0_u64);
    let target = state.target;
    use_effect_with(
        (
            character,
            selected_target,
            retry,
            queries,
            mode,
            prefill,
            seed,
        ),
        move |(character, _, _, queries, mode, prefill, seed)| {
            let (mode, prefill, seed) = (*mode, *prefill, *seed);
            let queries = queries.clone();
            let request = {
                let mut revision = sequence.borrow_mut();
                *revision = revision.wrapping_add(1);
                *revision
            };
            let alive = Rc::new(Cell::new(true));
            let pending = alive.clone();
            state.dispatch(WritingAction::Select {
                target,
                character: character.clone(),
            });
            state.dispatch(WritingAction::Loading {
                character: character.clone(),
                request,
            });
            let character = character.clone();
            let state = state.clone();
            spawn_local(async move {
                let result = load(&queries, &character).await.map(|mut study| {
                    let count = mode.prefix(prefill, study.session.total(), seed);
                    study.session = study.session.with_prefilled(count);
                    study
                });
                if pending.get() {
                    state.dispatch(WritingAction::Load {
                        character,
                        request,
                        result,
                    });
                }
            });
            move || alive.set(false)
        },
    );
}
