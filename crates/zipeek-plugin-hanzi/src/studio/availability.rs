use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_plugin_web::contexts::hanzi::use_hanzi_repository;
use zipeek_services::{dictionary::DbError, hanzi::{HanziAvailability, HanziRepository}};

#[derive(Clone)]
pub enum Availability {
    Loading,
    Ready(HanziAvailability),
    Failed(Rc<DbError>),
}

#[hook]
pub fn use_availability() -> (Availability, Callback<MouseEvent>) {
    let repository = use_hanzi_repository();
    let attempt = use_state(|| 0u32);
    let result = use_state(|| None::<(HanziRepository, u32, Availability)>);
    {
        let result = result.clone();
        use_effect_with((repository.clone(), *attempt), move |(repository, attempt)| {
            let repository = repository.clone();
            let attempt = *attempt;
            let active = Rc::new(Cell::new(true));
            let pending = active.clone();
            spawn_local(async move {
                let availability = match repository.availability().await {
                    Ok(coverage) => Availability::Ready(coverage),
                    Err(error) => {
                        log::warn!("Hanzi availability query failed: {error}");
                        Availability::Failed(Rc::new(error))
                    }
                };
                if pending.get() {
                    result.set(Some((repository, attempt, availability)));
                }
            });
            move || active.set(false)
        });
    }
    let availability = result.as_ref().filter(|(owner, version, _)| {
        owner == &repository && *version == *attempt
    }).map(|(_, _, availability)| availability.clone()).unwrap_or(Availability::Loading);
    let retry = Callback::from(move |_: MouseEvent| attempt.set(attempt.wrapping_add(1)));
    (availability, retry)
}
