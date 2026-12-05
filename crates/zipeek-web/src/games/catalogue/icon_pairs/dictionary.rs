use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_games::icon_pairs::{CatalogueStatus, spellings};

use crate::dictionary::use_word_query_service;

#[hook]
pub fn use_icon_dictionary() -> (CatalogueStatus, Callback<MouseEvent>) {
    let service = use_word_query_service();
    let status = use_state_eq(|| CatalogueStatus::Loading);
    let revision = use_state_eq(|| 0_u64);
    {
        let status = status.clone();
        use_effect_with((service, *revision), move |(service, _)| {
            let alive = Rc::new(Cell::new(true));
            let pending = alive.clone();
            let service = service.clone();
            status.set(CatalogueStatus::Loading);
            spawn_local(async move {
                let words = spellings();
                let result = service.by_simplified(&words).await;
                if !pending.get() {
                    return;
                }
                status.set(match result {
                    Ok(words) => CatalogueStatus::Ready(Rc::new(words)),
                    Err(error) => {
                        CatalogueStatus::Failed(format!("Could not load icon vocabulary: {error}"))
                    }
                });
            });
            move || alive.set(false)
        });
    }
    let retry = Callback::from(move |_: MouseEvent| revision.set(revision.wrapping_add(1)));
    ((*status).clone(), retry)
}
