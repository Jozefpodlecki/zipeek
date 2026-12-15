use std::{cell::Cell, rc::Rc};
use zipeek_hanzi_writing::practice::WritingAction;
use zipeek_pedagogy::writing::{PrefillAmount, WritingMode};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use zipeek_services::hanzi::HanziRepository;

use crate::WritingState;

#[hook]
pub fn use_reference_request(
    state: UseReducerHandle<WritingState>,
    queries: HanziRepository,
    character: String,
    retry: u64,
    mode: WritingMode,
    prefill: PrefillAmount,
    seed: u64,
) {
    let sequence = use_mut_ref(|| 0_u64);
    use_effect_with(
        (
            character,
            retry,
            queries,
            mode,
            prefill,
            seed,
        ),
        move |(character, _, queries, mode, prefill, seed)| {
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
                target: 0,
                character: character.clone(),
            });
            state.dispatch(WritingAction::Loading {
                character: character.clone(),
                request,
            });
            let character = character.clone();
            let state = state.clone();
            spawn_local(async move {
                let result = queries
                    .stroke_study(&character)
                    .await
                    .map(|mut study| {
                        let count = mode.prefix(prefill, study.session.total(), seed);
                        study.session = study.session.with_prefilled(count);
                        study
                    })
                    .map_err(|error| error.to_string());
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
