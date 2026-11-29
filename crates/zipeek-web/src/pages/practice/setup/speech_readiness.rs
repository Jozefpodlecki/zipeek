use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::local_speech;

pub(super) struct SpeechReadiness {
    pub status: UseStateHandle<Option<Result<(), String>>>,
    pub local_enabled: bool,
    pub on_retry: Callback<MouseEvent>,
}

#[hook]
pub(super) fn use_speech_readiness(required: bool) -> SpeechReadiness {
    let status = use_state(|| None::<Result<(), String>>);
    let revision = use_state(|| 0_u64);
    let local_enabled = local_speech::enabled();
    {
        let status = status.clone();
        use_effect_with(
            (required, local_enabled, *revision),
            move |(required, enabled, _)| {
                let live = Rc::new(Cell::new(true));
                if !required {
                    status.set(Some(Ok(())));
                } else if !enabled {
                    status.set(Some(Err(
                        "Enable Local Mandarin speech in Settings to use audio matching."
                            .to_owned(),
                    )));
                } else {
                    status.set(None);
                    let live_task = live.clone();
                    spawn_local(async move {
                        let result = match local_speech::service_capabilities().await {
                            Ok(capabilities) if capabilities.synthesis => Ok(()),
                            Ok(_) => Err("Local speech is running, but neural TTS is unavailable."
                                .to_owned()),
                            Err(_) => {
                                Err("Cannot reach the local speech server at 127.0.0.1:8799."
                                    .to_owned())
                            }
                        };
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
        local_enabled,
        on_retry,
    }
}

pub(super) fn start_gate_message(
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

#[cfg(test)]
mod tests {
    use super::start_gate_message;

    #[test]
    fn launch_message_preserves_eligibility_priority_and_speech_status() {
        assert_eq!(start_gate_message(false, "Choose exercises", true, &None), "Choose exercises");
        assert_eq!(start_gate_message(true, "", true, &None), "Checking local speech readiness...");
        assert_eq!(
            start_gate_message(true, "", true, &Some(Err("Speech unavailable".into()))),
            "Speech unavailable"
        );
        assert_eq!(start_gate_message(true, "", true, &Some(Ok(()))), "");
        assert_eq!(start_gate_message(true, "", false, &None), "");
    }
}
