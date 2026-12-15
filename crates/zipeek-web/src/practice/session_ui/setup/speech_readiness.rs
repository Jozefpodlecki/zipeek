use zipeek_plugin_web::contexts::speech::use_speech_service;
use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_application::speech::SpeechRequirements;
use zipeek_browser::local_speech;

pub struct SpeechReadiness {
    pub status: Option<Result<(), String>>,
    pub on_retry: Callback<MouseEvent>,
}

#[hook]
pub fn use_speech_readiness(requirements: SpeechRequirements) -> SpeechReadiness {
    let speech = use_speech_service();
    let snapshot = use_state_eq(|| None::<((SpeechRequirements, bool, u64), Result<(), String>)>);
    let revision = use_state_eq(|| 0_u64);
    let key = (requirements, local_speech::allowed(), *revision);
    {
        let snapshot = snapshot.clone();
        use_effect_with(key, move |key| {
            let live = Rc::new(Cell::new(true));
            snapshot.set(None);
            if key.0.required() {
                let key = *key;
                let pending = live.clone();
                spawn_local(async move {
                    let result = speech.check_requirements(key.0).await.map_err(|error| error.to_string());
                    if pending.get() {
                        snapshot.set(Some((key, result)));
                    }
                });
            }
            move || live.set(false)
        });
    }
    let status = if requirements.required() {
        snapshot.as_ref().filter(|(checked, _)| *checked == key).map(|(_, result)| result.clone())
    } else {
        Some(Ok(()))
    };
    let on_retry = Callback::from(move |_: MouseEvent| revision.set((*revision).wrapping_add(1)));
    SpeechReadiness { status, on_retry }
}
