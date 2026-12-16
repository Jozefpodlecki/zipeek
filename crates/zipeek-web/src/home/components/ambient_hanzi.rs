use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use web_sys::Element;
use yew::prelude::*;

use zipeek_services::hanzi::HanziRepository;
use crate::platform::database::context::DatabaseStatus;
use crate::platform::database::hooks::{use_database_status, use_dictionary};
use crate::shared::{AmbientField, AmbientMode};

#[hook]
fn use_ambient_characters() -> UseStateHandle<Vec<String>> {
    let status = use_database_status();
    let dictionary = use_dictionary();
    let database = match status {
        DatabaseStatus::Ready(_) => Some(
            dictionary
                .database()
                .expect("Ready dictionary must have a database"),
        ),
        _ => None,
    };
    let characters = use_state_eq(Vec::<String>::new);
    {
        let characters = characters.clone();
        use_effect_with(database, move |database| {
            let cancelled = Rc::new(Cell::new(false));
            characters.set(Vec::new());
            if let Some(database) = database {
                let repository = HanziRepository::new(database);
                let cancelled = cancelled.clone();
                spawn_local(async move {
                    let result = repository.ambient_characters().await;
                    if cancelled.get() {
                        return;
                    }
                    match result {
                        Ok(pool) => characters.set(pool),
                        Err(error) => log::warn!("Could not load ambient Hanzi: {error}"),
                    }
                });
            }
            move || cancelled.set(true)
        });
    }
    characters
}

#[derive(Properties, PartialEq)]
pub struct AmbientHanziProps {
    pub panel: Option<Element>,
}

#[function_component(AmbientHanzi)]
pub fn ambient_hanzi(props: &AmbientHanziProps) -> Html {
    let pool = use_ambient_characters();
    html! {
        <AmbientField
            characters={(*pool).clone()}
            panel={props.panel.clone()}
            mode={AmbientMode::Welcome}
        />
    }
}
