use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_ui::{attributes::DataAttributes, button::*};

use crate::platform::service_hooks::use_remote_speech_service;
use crate::shared::request_lifecycle::use_request_scope;

#[function_component(SpeechPairing)]
pub(super) fn speech_pairing() -> Html {
    let service = use_remote_speech_service();
    let identity = use_state(|| None);
    let feedback = use_state(|| None::<String>);
    let busy = use_state(|| true);
    let scope = use_request_scope();
    {
        let service = service.clone();
        let identity = identity.clone();
        let feedback = feedback.clone();
        let busy = busy.clone();
        let scope = scope.clone();
        use_effect_with((), move |_| {
            let ticket = scope.begin();
            spawn_local(async move {
                let result = service.pairing().await;
                if ticket.complete() {
                    busy.set(false);
                    match result {
                        Ok(value) => identity.set(value),
                        Err(error) => feedback.set(Some(error.to_string())),
                    }
                }
            });
        });
    }
    let action = |disconnect| {
        let service = service.clone();
        let identity = identity.clone();
        let feedback = feedback.clone();
        let busy = busy.clone();
        let scope = scope.clone();
        Callback::from(move |_| {
            let Some(ticket) = scope.try_begin() else {
                return;
            };
            busy.set(true);
            feedback.set(None);
            let service = service.clone();
            let identity = identity.clone();
            let feedback = feedback.clone();
            let busy = busy.clone();
            spawn_local(async move {
                let result = if disconnect {
                    service.disconnect().await.map(|()| None)
                } else {
                    service.import().await.map(Some)
                };
                if ticket.complete() {
                    busy.set(false);
                    match result {
                        Ok(value) => {
                            identity.set(value);
                            feedback.set(Some(if disconnect {
                                "Speech service disconnected."
                            } else {
                                "Pairing saved. Speech playback now uses this service when available."
                            }.into()));
                        }
                        Err(error) => feedback.set(Some(error.to_string())),
                    }
                }
            });
        })
    };
    let on_import = action(false);
    let on_disconnect = action(true);
    html! {
        <section
            class="space-y-3 rounded-xl border border-line p-3 sm:p-4"
            data-speech-pairing=""
        >
            <h3 class="font-semibold">{"LAN speech service"}</h3>
            <p class="text-sm text-muted">{"Import the pairing document from your trusted PC. Pairing selects its speech service for pronunciation; keep both devices on the same private network."}</p>
            if let Some(identity) = &*identity {
                <p
                    class="break-all text-sm"
                    data-speech-paired-host=""
                >
                    {identity.host.https_origin()}
                </p>
                <details class="text-xs text-muted">
                    <summary>{"Server identity"}</summary>
                    <p class="break-all">{format!("SHA-256: {}", identity.certificate_fingerprint)}</p>
                    <p>{format!("Device: {}", identity.device)}</p>
                </details>
                <p class="text-xs text-muted">{"Paired. Availability is checked when speech is requested."}</p>
            }
            <div class="flex flex-wrap gap-2">
                <Button
                    variant={ButtonVariant::CompactSecondary}
                    disabled={*busy}
                    on_click={on_import}
                    label="Import pairing document"
                    data={DataAttributes::default().with("data-speech-pair-import", "")}
                >
                    <span>{if *busy { "Working…" } else { "Import pairing document" }}</span>
                </Button>
                if identity.is_some() || feedback.is_some() {
                    <Button
                        variant={ButtonVariant::CompactSecondary}
                        disabled={*busy}
                        on_click={on_disconnect}
                        label="Disconnect speech service"
                        data={DataAttributes::default().with("data-speech-pair-disconnect", "")}
                    >
                        <span>{"Disconnect"}</span>
                    </Button>
                }
            </div>
            if let Some(message) = &*feedback {
                <p
                    role="status"
                    class="text-sm"
                    data-speech-pair-feedback=""
                >
                    {message}
                </p>
            }
        </section>
    }
}
