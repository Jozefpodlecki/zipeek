use crate::speech::use_speech_service;
use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::local_speech;

pub struct SpeechReadiness {
    pub status: UseStateHandle<Option<Result<(), String>>>,
    pub local_available: bool,
    pub on_retry: Callback<MouseEvent>,
}

#[hook]
pub fn use_speech_readiness(required: bool) -> SpeechReadiness {
    let speech = use_speech_service();
    let status = use_state(|| None::<Result<(), String>>);
    let revision = use_state(|| 0_u64);
    let local_available = local_speech::allowed();
    {
        let status = status.clone();
        use_effect_with(
            (required, local_available, *revision),
            move |(required, _, _)| {
                let live = Rc::new(Cell::new(true));
                if !required {
                    status.set(Some(Ok(())));
                } else {
                    status.set(None);
                    let live_task = live.clone();
                    spawn_local(async move {
                        let result = speech
                            .require_waveform()
                            .await
                            .map_err(|error| error.to_string());
                        if live_task.get() {
                            status.set(Some(result));
                        }
                    });
                }
                move || live.set(false)
            },
        );
    }
    let on_retry = Callback::from({
        let revision = revision.clone();
        move |_: MouseEvent| revision.set((*revision).wrapping_add(1))
    });
    SpeechReadiness {
        status,
        local_available,
        on_retry,
    }
}

pub fn start_gate_message(
    eligibility_ready: bool,
    eligibility_message: &str,
    needs_tts: bool,
    speech_status: &Option<Result<(), String>>,
) -> String {
    if !eligibility_ready {
        return eligibility_message.to_owned();
    }
    if !needs_tts {
        return String::new();
    }
    match speech_status {
        None => "Checking local speech readiness...".to_owned(),
        Some(Err(error)) => error.clone(),
        Some(Ok(())) => String::new(),
    }
}
