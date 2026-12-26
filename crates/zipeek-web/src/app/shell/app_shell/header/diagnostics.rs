use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::local_speech;
use zipeek_plugin_web::contexts::{
    notifications::use_notification_bus, speech::use_speech_service,
};
use zipeek_ui::button::Button;

use crate::{platform::browser::use_clipboard, settings::use_preferences_service};

#[function_component(RuntimeDiagnostics)]
pub fn runtime_diagnostics() -> Html {
    let open = use_state_eq(|| false);
    let toggle = {
        let open = open.clone();
        Callback::from(move |_: MouseEvent| open.set(!*open))
    };
    html! {
        <div
            class="relative"
            data-component="runtime-diagnostics"
        >
            <Button
                label="Runtime diagnostics"
                title="Runtime diagnostics"
                controls="runtime-diagnostics-panel"
                expanded={open.to_string()}
                on_click={toggle.clone()}
                class="grid size-10 place-items-center rounded-lg text-muted hover:bg-raised hover:text-ink"
            >
                <Icon
                    data={IconData::LUCIDE_BUG}
                    width="20px"
                    height="20px"
                />
            </Button>
            if *open { <DiagnosticsPanel on_close={toggle} /> }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct PanelProps {
    on_close: Callback<MouseEvent>,
}

#[function_component(DiagnosticsPanel)]
fn diagnostics_panel(props: &PanelProps) -> Html {
    let capabilities = use_state(|| None::<Result<local_speech::LocalSpeechCapabilities, String>>);
    let busy = use_state_eq(|| false);
    let speech = use_speech_service();
    let preferences = use_preferences_service();
    let clipboard_handle = use_clipboard();
    let source = use_state_eq(|| speech.latest_pronunciation_source());
    let notifications = use_notification_bus().speech.clone();
    let copy_status = use_state_eq(String::new);
    {
        let speech = speech.clone();
        let source = source.clone();
        use_effect_with(notifications, move |notifications| {
            let subscription =
                notifications.subscribe(move |_| source.set(speech.latest_pronunciation_source()));
            move || drop(subscription)
        });
    }
    let refresh = {
        let capabilities = capabilities.clone();
        let busy = busy.clone();
        Callback::from(move |_: ()| {
            busy.set(true);
            let capabilities = capabilities.clone();
            let busy = busy.clone();
            spawn_local(async move {
                capabilities.set(Some(
                    local_speech::service_capabilities()
                        .await
                        .map_err(|error| format!("{error:?}")),
                ));
                busy.set(false);
            });
        })
    };
    {
        let refresh = refresh.clone();
        use_effect_with((), move |_| refresh.emit(()));
    }
    let mut rows = vec![
        (
            "Application version".to_owned(),
            env!("CARGO_PKG_VERSION").to_owned(),
        ),
        (
            "Configured TTS provider".to_owned(),
            format!("{:?}", preferences.read().tts_provider),
        ),
        (
            "Last selected playback source".to_owned(),
            (*source)
                .as_ref()
                .map(|value| value.as_str())
                .unwrap_or("None")
                .to_owned(),
        ),
    ];
    for (label, expressive) in [("Pronunciation", false), ("Expressive", true)] {
        rows.push((
            format!("{label} voice policy"),
            local_speech::voice_preference(expressive).unwrap_or_else(|| "Service default".into()),
        ));
        rows.push((
            format!("{label} last requested speaker"),
            local_speech::last_selected_speaker(expressive)
                .unwrap_or_else(|| "Default / not requested".into()),
        ));
    }
    match &*capabilities {
        Some(Ok(value)) => {
            rows.push((
                "Local synthesis available".into(),
                value.synthesis.to_string(),
            ));
            rows.push((
                "Local recognition available".into(),
                value.recognition.to_string(),
            ));
            for (key, label) in [
                ("service_version", "Service version"),
                ("tts_backend", "Local synthesis backend"),
                ("neural_tts_status", "Neural TTS status"),
                ("tts_checkpoint", "Configured TTS checkpoint"),
                ("tts_device", "Configured TTS device"),
                ("tts_supported_speaker_keys", "Supported speakers"),
                ("neural_tts_failure", "TTS failure"),
                ("neural_stt_status", "Neural STT status"),
                ("stt_checkpoint", "Configured STT checkpoint"),
                ("stt_device", "Configured STT device"),
                ("neural_stt_failure", "STT failure"),
            ] {
                rows.push((
                    label.into(),
                    value
                        .diagnostics
                        .get(key)
                        .cloned()
                        .unwrap_or_else(|| "Not reported".into()),
                ));
            }
        }
        Some(Err(error)) => rows.push(("Local service query failed".into(), error.clone())),
        None => rows.push(("Local service".into(), "Loading…".into())),
    }
    let copy = {
        let details = rows
            .iter()
            .map(|(key, value)| format!("{key}: {value}"))
            .collect::<Vec<_>>()
            .join("\n");
        let copy_status = copy_status.clone();
        Callback::from(move |_: MouseEvent| {
            let clipboard = clipboard_handle.clone();
            let details = details.clone();
            let copy_status = copy_status.clone();
            spawn_local(async move {
                copy_status.set(if clipboard.write_nonempty_text(&details).await.is_ok() {
                    "Copied".into()
                } else {
                    "Copy failed".into()
                });
            });
        })
    };
    html! {
        <section
            id="runtime-diagnostics-panel"
            aria-label="Runtime diagnostics"
            class="absolute left-0 top-full z-50 mt-2 max-h-[75vh] w-[min(28rem,70vw)] overflow-auto rounded-xl border border-line bg-surface p-4 text-ink shadow-xl"
        >
            <div class="flex items-center justify-between gap-2">
                <h2 class="font-semibold">{"Runtime diagnostics"}</h2>
                <Button
                    label="Close diagnostics"
                    on_click={props.on_close.clone()}
                ><Icon data={IconData::LUCIDE_X} /></Button>
            </div>
            <dl class="my-3 grid gap-2 text-sm">
                {for rows.iter().map(|(key, value)| html! { <div><dt class="text-muted">{key}</dt><dd class="break-all">{value}</dd></div> })}
            </dl>
            <div class="flex flex-wrap gap-2">
                <Button
                    disabled={*busy}
                    on_click={Callback::from(move |_: MouseEvent| refresh.emit(()))}
                >{"Refresh"}</Button>
                <Button on_click={copy}>{"Copy diagnostics"}</Button>
            </div>
            <p aria-live="polite">{&*copy_status}</p>
        </section>
    }
}
